// Copyright (c) 2026 Kevin J. Rice
// Node runs the Python API checks without adding a Python test dependency.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = fileURLToPath(new URL("../../", import.meta.url));

test(
  "assistant_gate: Given the checkout package, when the gate checks run, then both modes import it",
  { timeout: 60000 },
  () => {
    const gate = readFileSync(`${root}tools/gate.sh`, "utf8");
    const section = gate.split('\nstep "assistant descriptions:')[1];
    assert.ok(section, "the gate has an assistant descriptions step");
    const commands = section
      .slice(section.indexOf("\n") + 1)
      .split("\nstep ")[0];
    const result = spawnSync("bash", ["-euc", commands], {
      cwd: root,
      env: process.env,
      encoding: "utf8",
      timeout: 55000,
      maxBuffer: 1024 * 1024,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal((result.stdout.match(/assistant: good,/g) || []).length, 2);
  },
);

const prelude = String.raw`
import array, csv, inspect, math, random, re, statistics, struct
from pathlib import Path
import pyrmathconv as rc
from pyrmathconv import _native
from pyrmathconv._transforms import LINEAR, NONLINEAR
ROOT = Path.cwd()

def buffer(n, single=False):
    return array.array('f' if single else 'd', [0]) * n

def close(got, want, tol=1e-6):
    assert len(got) == len(want), (len(got), len(want))
    for a, b in zip(got, want, strict=True):
        assert abs(a-b) <= tol * max(1, abs(b)), (a, b)

def arguments(name, single=False, complex_values=False):
    x, k = [0.5, 1., 1.5, 2.], [0.5, 0.25]
    if complex_values:
        x = [complex(v, v / 3) for v in x]
        k = [complex(v, -v / 2) for v in k]
    args = {'k': [1.] if name == 'tikhonov_lcurve' else k}
    if name in NONLINEAR:
        args['y'] = x
        n = len(x)
        args['scratch'] = buffer(2 * rc.wiener_scratch_len(n), single)
        if name == 'wiener_deconvolve': args['snr'] = 4.
        if name == 'wiener_deconvolve_nsr': args['nsr'] = [0.25] * n
        if name == 'tikhonov_gcv': args['lambda_'] = 0.25
    else:
        args['x'] = x
        n = len(x) if name.startswith('circular') else len(x) + len(k) - 1
        if not name.startswith('circular'): args['mode'] = 0
        if name.endswith('3d'):
            args.update(shape=[1, 1, len(x)], k_shape=[1, 1, len(k)])
        if name.startswith(('fft', 'oa')):
            helper = rc.oa_scratch_len if name.startswith('oa') else rc.fft_scratch_len
            args['scratch'] = buffer(2 * helper(len(x), len(k)), single)
    if name != 'tikhonov_gcv': args['out'] = buffer(n * (2 if complex_values else 1), single)
    return args

def invoke(name, single=False, complex_values=False, **kw):
    args = arguments(name, single, complex_values)
    result = getattr(rc, name + ('_f32' if single else ''))(**(args | kw))
    return result, args.get('out', buffer(0, single))
`;

function scenario(name, source) {
  test(name, { timeout: 60000 }, () => {
    const result = spawnSync(
      process.env.RICEMATH_PYTHON || "python3",
      ["-c", prelude + source],
      {
        cwd: root,
        env: {
          ...process.env,
          PYTHONPATH: process.env.RICEMATH_PYTHON ? "" : `${root}python`,
        },
        encoding: "utf8",
        timeout: 55000,
        maxBuffer: 1024 * 1024,
      },
    );
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
  });
}

scenario(
  "python_header_coverage: Given required C declarations, when inspected, then all have public bindings",
  String.raw`
header = (ROOT / 'capi/include/ricemath_conv.h').read_text()
required = set(LINEAR + NONLINEAR) | {'convolve_exact', 'circular_convolve_3d', 'exact_scratch_len', 'output_len_3d', 'u_work_len', 'u3_work_len'}
declared = set(re.findall(r'\brm_conv_(\w+)\(', header))
checked = set()
for name in declared:
    base = name.removesuffix('_f32').removesuffix('_u')
    if base not in required: continue
    assert name in rc.__all__, name
    assert callable(getattr(rc, name)), name
    checked.add(base)
assert checked == required, required - checked
# Every C uncertainty declaration has both precisions and an explicit public call.
for name in (*LINEAR, *NONLINEAR):
    for suffix in ('', '_f32'):
        public = name + '_u' + suffix
        assert public in declared and public in rc.__all__, public
assert rc.exact_scratch_len(3, 2) >= 0
assert rc.output_len_3d([2, 3, 4], [1, 2, 2], 0) == 2 * 4 * 5
assert rc.u_work_len(4, 2, 0) > 0
assert rc.u3_work_len([1, 1, 4], [1, 1, 2], 0) > 0
`,
);

scenario(
  "python_fixture_parity: Given generated Rust rows, when replayed, then values and errors agree",
  String.raw`
seen = set()
for single in (False, True):
    path = ROOT / 'tests/fixtures' / ('values_f32.tsv' if single else 'values.tsv')
    with path.open() as stream:
        rows = csv.DictReader((s for s in stream if not s.startswith('#')), delimiter='\t')
        for row in rows:
            name = row['function']
            if name not in LINEAR + ('wiener_deconvolve',): continue
            def values(text):
                v = [] if text == 'empty' else [float(a) for a in text.split(',')]
                return [complex(*v[i:i+2]) for i in range(0, len(v), 2)] if row['kind'] == 'c' else v
            # The C deconvolution ABI accepts real samples only.
            if row['kind'] == 'c' and name == 'wiener_deconvolve': continue
            args = arguments(name, single, row['kind'] == 'c')
            args['y' if name == 'wiener_deconvolve' else 'x'] = values(row['x'])
            args['k'] = values(row['k'])
            if 'mode' in args: args['mode'] = {'full': 0, 'same': 1, 'valid': 2}[row['mode']]
            if 'snr' in args: args['snr'] = float(row['param'])
            args['out'] = buffer(int(row['out']) * (2 if row['kind'] == 'c' else 1), single)
            # Deliberately generous scratch leaves the fixture's output-length errors observable.
            if 'scratch' in args: args['scratch'] = buffer(20000, single)
            fn = getattr(rc, name + ('_f32' if single else ''))
            if row['error'] != '-':
                try: fn(**args)
                except (rc.ConvError, ValueError) as error:
                    assert row['error'].split(':')[-1] in str(error), (row, error)
                else: raise AssertionError(row)
                continue
            count = fn(**args)
            got = list(args['out'][:count * (2 if row['kind'] == 'c' else 1)])
            want = values(row['o'])
            if row['kind'] == 'c': want = [c for z in want for c in (z.real, z.imag)]
            assert len(got) == len(want), row
            eps, tiny = (2**-23, 2**-126) if single else (2**-52, 2**-1022)
            scales = [float(s) for s in row['scale'].split(',')]
            kind, factor = row['tol'].split(':')
            if any(not math.isfinite(v) for v in want):
                for a,b in zip(got,want,strict=True):
                    assert (math.isnan(a) and math.isnan(b)) or a == b, row
            elif kind == 'norm':
                assert math.hypot(*(a-b for a,b in zip(got,want,strict=True))) <= float(factor)*(eps*scales[0]+tiny), row
            else:
                if row['kind'] == 'c': scales = [s for s in scales for _ in range(2)]
                for a,b,s in zip(got,want,scales,strict=True):
                    assert abs(a-b) <= float(factor)*(eps*s+tiny), (name,row['case'],a,b)
            seen.add(name)
assert seen == set(LINEAR) - {'convolve_3d'} | {'wiener_deconvolve'}, seen
# NSR/GCV use their own generated fixture layout, including invalid work buffers.
for single in (False, True):
    path = ROOT / 'tests/data' / ('wiener_nsr_f32.tsv' if single else 'wiener_nsr.tsv')
    covered = set()
    for line in path.read_text().splitlines():
        if line.startswith('#') or not line: continue
        row = line.split('\t')
        name, case, kind, param, y, k, nout, nscratch, error, expected, factor, scale, external = row
        if kind != 'r': continue
        def real_values(text):
            return [] if text == 'empty' else [float(v) for v in text.split(',')]
        args = {'y': real_values(y), 'k': real_values(k), 'scratch': buffer(2*int(nscratch),single)}
        if name == 'wiener_deconvolve_nsr':
            args.update(nsr=real_values(param),out=buffer(int(nout),single))
        else: args['lambda_'] = float(param)
        fn = getattr(rc,name+('_f32' if single else ''))
        if error != '-':
            try: fn(**args)
            except rc.ConvError as caught: assert error in str(caught), (case,error,caught)
            else: raise AssertionError((name,case,error))
            continue
        value = fn(**args)
        got = list(args['out'][:value]) if name == 'wiener_deconvolve_nsr' else [value]
        eps,tiny = (2**-23,2**-126) if single else (2**-52,2**-1022)
        for target,multiplier in ((expected,1),(external,4)):
            want = real_values(target)
            assert len(got) == len(want)
            assert math.hypot(*(a-b for a,b in zip(got,want,strict=True))) <= multiplier*float(factor)*(eps*float(scale)+tiny),(name,case)
        covered.add(name)
    assert covered == {'wiener_deconvolve_nsr','tikhonov_gcv'},covered
# Volume and exact rows have definition-based Rust tests rather than generated TSV rows.
for single in (False, True):
    for name in ('convolve_3d', 'circular_convolve_3d'):
        _, out = invoke(name, single)
        x, k = arguments(name)['x'], arguments(name)['k']
        expected = [0.] * (len(x) + len(k) - 1)
        for i,a in enumerate(x):
            for j,b in enumerate(k): expected[i+j] += a*b
        if name.startswith('circular'):
            expected = [sum(expected[i::len(x)]) for i in range(len(x))]
        close(out, expected)
        args = arguments(name, single) | {'shape': [1, 1, 3]}
        try: getattr(rc,name + ('_f32' if single else ''))(**args)
        except rc.ConvError: pass
        else: raise AssertionError('invalid volume shape accepted')
x, k = [-(1<<63), (1<<63)-1], [(1<<63)-1]
assert rc.convolve_exact(x,k) == [a*k[0] for a in x]
for x,k in (([],[1]),([1],[])):
    try: rc.convolve_exact(x,k)
    except rc.ConvError: pass
    else: raise AssertionError('empty exact input accepted')
`,
);

scenario(
  "python_uncertainty_parity: Given valid uncertainties, when called, then value bits and zero uncertainties are preserved",
  String.raw`
for single in (False, True):
    for name in (*LINEAR, *NONLINEAR):
        ordinary, out = invoke(name, single)
        for sd in (0.1, [0.1], [0.1, 0.2, 0.3, 0.4]):
            (result, uncertainty), uncertain_out = invoke(name, single, std_dev=sd)
            assert struct.pack('d', result) == struct.pack('d', ordinary), name
            assert out.tobytes() == uncertain_out.tobytes(), name
            u = [uncertainty] if isinstance(uncertainty, float) else uncertainty
            assert len(u) == (1 if name == 'tikhonov_gcv' else len(out)), name
            assert all(math.isfinite(s) and s >= 0 for s in u), name
        (_, uncertainty), _ = invoke(name, single, std_dev=0.)
        assert all(s == 0 for s in ([uncertainty] if isinstance(uncertainty,float) else uncertainty)), name
    for name in LINEAR:
        ordinary, out = invoke(name, single, True)
        for sd in (0.1, {'real': [0.1, 0.2, 0.3, 0.4], 'imag': 0.2}):
            (n,u), actual = invoke(name, single, True, std_dev=sd, std_dev_k={'real': 0.01, 'imag': [0.02,0.03]})
            assert n == ordinary and actual.tobytes() == out.tobytes(), name
            assert len(u.real) == len(u.imag) == len(u.covariance) == n
        (_,u), _ = invoke(name, single, True, std_dev=0.)
        assert all(v == 0 for v in u.real + u.imag + u.covariance)
`,
);

scenario(
  "python_invalid_uncertainty: Given invalid std_dev, when called, then every affected API names it",
  String.raw`
for single in (False, True):
    for name in (*LINEAR, *NONLINEAR):
        for bad in (-1., -1e-50, math.nan, math.inf, [0.1,0.2,0.3], []):
            try: invoke(name, single, std_dev=bad)
            except ValueError as error: assert 'std_dev' in str(error), (name,error)
            else: raise AssertionError((name,single,bad))
        if name in LINEAR:
            for bad in (-1., math.inf, [0.1,0.2,0.3], {'real': 0., 'imag': math.nan}, {'real': 0.}):
                try: invoke(name, single, True, std_dev=bad)
                except ValueError as error: assert 'std_dev' in str(error), (name,error)
                else: raise AssertionError((name,single,bad))
            try: invoke(name, single, std_dev_k=-1.)
            except ValueError as error: assert 'std_dev' in str(error)
            else: raise AssertionError(name)
`,
);

scenario(
  "python_propagation_references: Given direct sums and seeded Monte Carlo, when propagated, then variances and covariance agree",
  String.raw`
for name in LINEAR:
    args = arguments(name)
    x, k = args['x'], args['k']
    sx, sk = [0.1,0.2,0.3,0.4], [0.01,0.02]
    expected = [0.] * (len(x)+len(k)-1)
    if 'correlate' in name:
        k,sk = k[::-1],sk[::-1]
    for i,a in enumerate(x):
        for j,b in enumerate(k):
            expected[i+j] += sx[i]**2*b**2 + a*a*sk[j]**2 + sx[i]**2*sk[j]**2
    if name.startswith('circular'):
        expected = [sum(expected[i::len(x)]) for i in range(len(x))]
        if 'correlate' in name: expected = expected[len(k)-1:] + expected[:len(k)-1]
    (_,u),_ = invoke(name,std_dev=sx,std_dev_k=[0.01,0.02])
    close([s*s for s in u],expected,1e-10)
# One uncertain complex product: exact component variances and covariance.
x,k = complex(2,1),complex(3,-2)
out=buffer(2)
_,u=rc.convolve([x],[k],0,out,std_dev={'real':.1,'imag':.2})
close([u.real[0]**2,u.imag[0]**2,u.covariance[0]], [.1**2*k.real**2+.2**2*k.imag**2,.1**2*k.imag**2+.2**2*k.real**2,(.1**2-.2**2)*k.real*k.imag],1e-12)
amplitude,phase=u.amplitude_phase([x*k])
assert amplitude[0]>0 and phase[0]>0
try: rc.ComplexUncertainty([0.],[0.],[0.]).amplitude_phase([0j])
except ValueError: pass
else: raise AssertionError('zero amplitude accepted')
# Fixed seed and predeclared 8% tolerance on sample standard deviations (4000 draws).
rng=random.Random(20261223)
y=[.5,1.,1.5,2.]
sigma=.001
for name in NONLINEAR:
    (value,u),_=invoke(name,std_dev=sigma)
    samples=[]
    for _ in range(4000):
        args=arguments(name) | {'y':[v+rng.gauss(0,sigma) for v in y]}
        if name == 'tikhonov_lcurve':
            # Propagation conditions on the chosen strength, as the public page states.
            args['snr'] = 1 / value
            result = rc.wiener_deconvolve(**args)
        else:
            result=getattr(rc,name)(**args)
        samples.append(result if name=='tikhonov_gcv' else args['out'][0])
    predicted=u if name=='tikhonov_gcv' else u[0]
    assert abs(statistics.stdev(samples)/predicted-1)<.08,(name,predicted,statistics.stdev(samples))
`,
);

scenario(
  "python_documented_api: Given the user page, when checked and executed, then inputs units and uncertainty are documented",
  String.raw`
text=(ROOT/'docs/pages/python.md').read_text()
for name in (*LINEAR,*NONLINEAR,'convolve_exact','circular_convolve_3d','convolve_3d_u'):
    assert chr(96)+name+chr(96) in text,name
assert 'Independent sample errors' in text
assert 'first-derivative propagation' in text
assert 'radians' in text and 'covariance' in text
code=re.search(chr(96)*3+'python\n(.*?)'+chr(96)*3,text,re.S).group(1)
exec(compile(code,'docs/pages/python.md','exec'))
`,
);

scenario(
  "python_completion_guardrails: Given installed adapters, when introspected, then explicit uncertainty signatures stay callable",
  String.raw`
for single in (False,True):
    for name in (*LINEAR,*NONLINEAR):
        args=arguments(name,single)
        explicit=name+'_u'+('_f32' if single else '')
        params=inspect.signature(getattr(rc,explicit)).parameters
        args['std_dev']=0.1
        if 'std_dev_k' in params: args['std_dev_k']=0.02
        if 'out_std' in params: args['out_std']=buffer(len(args['out']),single)
        args['work']=buffer(1000,single)
        result=getattr(rc,explicit)(**args)
        assert result is not None
`,
);

scenario(
  "python_baseline_peaks: Given the reference files, when the Python functions run, then they match within 1e-12 and a bad degree raises",
  String.raw`
def cells(text):
    return [float(v) for v in text.split(',')] if text else []
def rows(file, name):
    for line in (ROOT/'tests/data'/file).read_text().splitlines():
        cols = line.split('\t')
        if not line.startswith('#') and cols[0] == name:
            yield cols
count = 0
for r in rows('baseline.tsv', 'baseline_two_ranges'):
    x, y, want = cells(r[6]), cells(r[7]), cells(r[8])
    p = [float(v) for v in r[2:6]]
    baseline, corrected = rc.baseline_two_ranges(x, y, p[:2], p[2:])
    assert len(baseline) == len(x)
    assert all(abs(a - b) <= 1e-12 for a, b in zip(baseline, want))
    count += 1
for r in rows('peaks.tsv', 'find_peaks'):
    if r[1] == 'gauss':
        continue
    x, y, want = cells(r[6]), cells(r[7]), cells(r[8])
    p = [float(v) for v in r[2:6]]
    lim = lambda v: v if math.isfinite(v) else None
    peaks = rc.find_peaks(x, y, min_height=lim(p[3]), min_prominence=lim(p[1]), min_distance=lim(p[2]), width_fraction=p[0])
    assert len(peaks) * 10 == len(want), r[1]
    for i, peak in enumerate(peaks):
        assert peak.index == want[i * 10] and abs(peak.height - want[i * 10 + 2]) <= 1e-12
    count += 1
assert count > 0
try:
    rc.baseline_polynomial([0., 1, 2, 3], [0., 1, 2, 3], 9)
except rc.InvalidInputError as e:
    assert 'degree' in str(e)
else:
    raise AssertionError('degree 9 accepted')
`,
);

scenario(
  "python_baseline_peaks_page: Given the Python page, when its baseline example runs, then it prints the documented output",
  String.raw`
import contextlib, io
text=(ROOT/'docs/pages/python.md').read_text().split('## Baseline and peaks')[1]
code=re.search(chr(96)*3+'python\n(.*?)'+chr(96)*3,text,re.S).group(1)
shown=re.search(chr(96)*3+'text\n(.*?)'+chr(96)*3,text,re.S).group(1)
buffer_out=io.StringIO()
with contextlib.redirect_stdout(buffer_out):
    exec(compile(code,'docs/pages/python.md','exec'))
assert buffer_out.getvalue()==shown,(buffer_out.getvalue(),shown)
for name in ('find_peaks','baseline_two_ranges','peak_snr_u','noise_std'):
    assert chr(96)+name in text,name
`,
);
