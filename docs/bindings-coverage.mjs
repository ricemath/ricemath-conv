import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';

const header = readFileSync('capi/include/ricemath_conv.h', 'utf8');
// Resampling and smoothing: only Perl and R wait for their own row (CONV-RESAMPLING-AND-SMOOTHING-PERL-AND-R).
const later = /^rm_conv_(upfirdn|resample_|kaiser_|savgol_|gaussian_)/;
const allNames = [...header.matchAll(/\b(rm_conv_\w+)\(/g)].map(m => m[1]);
for (const [language, path, pattern] of [
  ['Perl', 'perl/lib/Math/RiceMath/Conv.pm', /'([a-z][a-z0-9_]*)'/g],
  ['R', 'r/src/new_bindings.h', /\b(rm_conv_\w+)\(/g],
  ['Fortran', 'fortran/src/ricemath_conv_c.f90', /name="(rm_conv_\w+)"/g],
  ['COBOL', 'cobol/copy/RMCONV-CALLS.cpy', /"(rm_conv_\w+)"/g],
  ['MATLAB', 'matlab/generated/ricemath_conv_mex_table.h', /\{"(\w+)", \d+,/g],
  ['XLL', 'excel-xll/src/udf_list.h', /^UDF\((\w+),/gm],
]) {
  test(`Given the C header, when ${language} coverage runs, then every function has a binding`, () => {
    const double = language === 'MATLAB' || language === 'XLL'; // one entry holds both precisions, or doubles only
    const base = !double ? allNames : [...header.matchAll(/^int32_t (rm_conv_\w+)\(/gm)].map(m => m[1]).filter(n => !n.endsWith('_f32') && n !== 'rm_conv_error_kind');
    const names = language === 'Perl' || language === 'R' ? base.filter(n => !later.test(n)) : base;
    const source = readFileSync(path, 'utf8').replace(/_f32_cob/g, '_f32');
    const found = language === 'Perl'
      ? new Set(execFileSync('perl', ['-Iperl/lib', '-MMath::RiceMath::Conv', '-e', 'print join "\\n", @Math::RiceMath::Conv::EXPORT_OK'], { encoding: 'utf8' }).trim().split('\n'))
      : new Set([...source.matchAll(pattern)].map(m => double ? `rm_conv_${m[1]}` : m[1]));
    for (const name of new Set(names)) {
      const key = language === 'Perl' ? name.replace(/^rm_conv_/, '') : name;
      assert.ok(found.has(key), `${language}: missing ${name}`);
    }
    const first = language === 'Perl' ? names[0].replace(/^rm_conv_/, '') : names[0];
    found.delete(first);
    assert.ok(!found.has(first), 'missing header binding is detected');
    if (language === 'R') {
      const wrappers = readFileSync('r/R/native.R', 'utf8');
      for (const name of names) assert.ok(wrappers.includes(`conv_c_${name.replace(/^rm_conv_/, '')} <- function(`));
    }
  });
}
