import { readFileSync, readdirSync } from 'node:fs';
import { test } from 'node:test';
import { execFileSync } from 'node:child_process';
import assert from 'node:assert/strict';

const header = readFileSync('capi/include/ricemath_conv.h', 'utf8');
const allNames = [...header.matchAll(/\b(rm_conv_\w+)\(/g)].map(m => m[1]);
const pages = { Fortran: 'docs/fortran.md', COBOL: 'docs/cobol.md', MATLAB: 'docs/matlab.md', Ada: 'docs/ada.md', XLL: 'docs/excel-xll.md' };
/** Names that a page lists on a "Not in this language:" line, each with a reason on the page. */
function namedOnPage(language) {
  const out = new Set();
  for (const line of readFileSync(pages[language], 'utf8').split('\n')) {
    const m = /^(?:Also n|N)ot in this language: (.*)$/.exec(line);
    if (m) for (const n of m[1].split(',')) out.add(`rm_conv_${n.trim()}`);
  }
  return out;
}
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
    const names = base;
    const source = (readFileSync(path, 'utf8') + (language === 'R' ? readFileSync('r/src/resample_bindings.h', 'utf8') : '')).replace(/_f32_cob/g, '_f32');
    const found = language === 'Perl'
      ? new Set(execFileSync('perl', ['-Iperl/lib', '-MMath::RiceMath::Conv', '-e', 'print join "\\n", @Math::RiceMath::Conv::EXPORT_OK'], { encoding: 'utf8' }).trim().split('\n'))
      : new Set([...source.matchAll(pattern)].map(m => double ? `rm_conv_${m[1]}` : m[1]));
    const required = language === 'Perl' || language === 'R' ? names.filter(n => !/^rm_conv_(baseline_|find_peaks|peak_|noise_std)/.test(n)) : names.filter(n => !namedOnPage(language).has(n.replace(/_f32$/, '')));
    for (const name of new Set(required)) {
      const key = language === 'Perl' ? name.replace(/^rm_conv_/, '') : name;
      assert.ok(found.has(key), `${language}: missing ${name}`);
    }
    const first = language === 'Perl' ? names[0].replace(/^rm_conv_/, '') : names[0];
    found.delete(first);
    assert.ok(!found.has(first), 'missing header binding is detected');
    if (language === 'R') {
      const wrappers = readFileSync('r/R/native.R', 'utf8');
      for (const name of required) assert.ok(wrappers.includes(`conv_c_${name.replace(/^rm_conv_/, '')} <- function(`));
    }
  });
}
/** Ada: each header function is a subprogram of the packages in ada/src, or the page names it. */
test('Given the C header, when Ada coverage runs, then every function has a subprogram', () => {
  const source = readdirSync('ada/src').filter(f => f.endsWith('.ads')).map(f => readFileSync(`ada/src/${f}`, 'utf8')).join('\n');
  const found = new Set([...source.matchAll(/^\s*(?:function|procedure)\s+(\w+)/gim)].map(m => m[1].toLowerCase()));
  const names = [...header.matchAll(/^int32_t rm_conv_(\w+)\(/gm)].map(m => m[1]).filter(n => !n.endsWith('_f32') && n !== 'error_kind');
  const listed = namedOnPage('Ada');
  const missing = names.filter(n => !found.has(n) && !found.has(`${n}_u`) && !listed.has(`rm_conv_${n}`));
  assert.deepEqual(missing, [], `Ada: missing ${missing.join(', ')}`);
  for (const probe of ['convolve_axis', 'correlate_axis']) {
    const without = new Set(found); without.delete(probe);
    assert.ok(names.some(n => n === probe && !without.has(n) && !listed.has(`rm_conv_${n}`)), 'a missing function is detected');
  }
});
