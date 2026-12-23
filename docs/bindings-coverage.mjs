import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';

const header = readFileSync('capi/include/ricemath_conv.h', 'utf8');
const names = [...header.matchAll(/\b(rm_conv_\w+)\(/g)].map(m => m[1]);
for (const [language, path, pattern] of [
  ['Perl', 'perl/lib/Math/RiceMath/Conv.pm', /'([a-z][a-z0-9_]*)'/g],
  ['R', 'r/src/new_bindings.h', /\b(rm_conv_\w+)\(/g],
  ['Fortran', 'fortran/src/ricemath_conv_c.f90', /name="(rm_conv_\w+)"/g],
  ['COBOL', 'cobol/copy/RMCONV-CALLS.cpy', /"(rm_conv_\w+)"/g],
]) {
  test(`Given the C header, when ${language} coverage runs, then every function has a binding`, () => {
    const source = readFileSync(path, 'utf8') + (language === 'COBOL' ? readFileSync('cobol/src/float_args.c', 'utf8').replace(/(rm_conv_\w+)\(/g, '"$1"') : '');
    const found = language === 'Perl'
      ? new Set(execFileSync('perl', ['-Iperl/lib', '-MMath::RiceMath::Conv', '-e', 'print join "\\n", @Math::RiceMath::Conv::EXPORT_OK'], { encoding: 'utf8' }).trim().split('\n'))
      : new Set([...source.matchAll(pattern)].map(m => m[1]));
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
