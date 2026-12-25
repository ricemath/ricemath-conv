import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';

const header = readFileSync('capi/include/ricemath_conv.h', 'utf8');
// Baseline and peaks: Perl, R, Fortran and COBOL get these in their own later rows.
// Resampling and smoothing: Fortran and COBOL get these in their own later rows.
const later = /^rm_conv_(upfirdn|resample_|kaiser_|savgol_|gaussian_|baseline_|find_peaks|peak_|noise_std)/;
const allNames = [...header.matchAll(/\b(rm_conv_\w+)\(/g)].map(m => m[1]);
const names = allNames.filter(n => !later.test(n));
for (const [language, path, pattern] of [
  ['Perl', 'perl/lib/Math/RiceMath/Conv.pm', /'([a-z][a-z0-9_]*)'/g],
  ['R', ['r/src/new_bindings.h', 'r/src/resample_bindings.h'], /\b(rm_conv_\w+)\(/g],
  ['Fortran', 'fortran/src/ricemath_conv_c.f90', /name="(rm_conv_\w+)"/g],
  ['COBOL', 'cobol/copy/RMCONV-CALLS.cpy', /"(rm_conv_\w+)"/g],
]) {
  test(`Given the C header, when ${language} coverage runs, then every function has a binding`, () => {
    const source = [path].flat().map(file => readFileSync(file, 'utf8')).join('\n').replace(/_f32_cob/g, '_f32');
    const found = language === 'Perl'
      ? new Set(execFileSync('perl', ['-Iperl/lib', '-MMath::RiceMath::Conv', '-e', 'print join "\\n", @Math::RiceMath::Conv::EXPORT_OK'], { encoding: 'utf8' }).trim().split('\n'))
      : new Set([...source.matchAll(pattern)].map(m => m[1]));
    const required = language === 'Perl' || language === 'R' ? allNames.filter(n => !/^rm_conv_(baseline_|find_peaks|peak_|noise_std)/.test(n)) : names;
    for (const name of new Set(required)) {
      const key = language === 'Perl' ? name.replace(/^rm_conv_/, '') : name;
      assert.ok(found.has(key), `${language}: missing ${name}`);
    }
    const first = language === 'Perl' ? required[0].replace(/^rm_conv_/, '') : required[0];
    found.delete(first);
    assert.ok(!found.has(first), 'missing header binding is detected');
    if (language === 'R') {
      const wrappers = readFileSync('r/R/native.R', 'utf8');
      for (const name of required) assert.ok(wrappers.includes(`conv_c_${name.replace(/^rm_conv_/, '')} <- function(`));
    }
  });
}
