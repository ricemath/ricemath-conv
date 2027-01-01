//! Checks of the pyo3 package files: the root workspace leaves it out, its manifest is pinned and
//! linted like the root, and its source has no `unsafe` and no numpy.

use core::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

type Outcome = Result<(), Box<dyn Error>>;

fn package() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn root() -> PathBuf {
    package().join("../..")
}

fn read(path: &Path) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(path)?)
}

/// The lines of the table `header` in `text`: no comments, no empty lines, up to the next table.
fn table(text: &str, header: &str) -> Vec<String> {
    text.lines()
        .skip_while(|line| line.trim() != header)
        .skip(1)
        .take_while(|line| !line.trim_start().starts_with('['))
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(String::from)
        .collect()
}

// Given the root Cargo.toml, when `cargo metadata` runs at the root, then python/pyo3 is not a
// workspace member and the [workspace] exclude list holds "python/pyo3".
#[test]
fn pyo3_package_is_excluded_from_the_root_workspace() -> Outcome {
    let output = Command::new(env!("CARGO"))
        .args([
            "metadata",
            "--offline",
            "--no-deps",
            "--format-version",
            "1",
        ])
        .current_dir(root())
        .output()?;
    assert!(output.status.success(), "cargo metadata failed");
    let metadata = String::from_utf8(output.stdout)?;
    assert!(
        metadata.contains("\"ricemath-conv\""),
        "metadata names no root package"
    );
    assert!(
        !metadata.contains("pyrmathconv-native-pyo3"),
        "pyo3 package is in the root workspace"
    );
    let workspace = table(&read(&root().join("Cargo.toml"))?, "[workspace]");
    assert!(
        workspace.contains(&"exclude = [\"python/pyo3\"]".to_owned()),
        "root [workspace] has no exclude of python/pyo3: {workspace:?}"
    );
    Ok(())
}

// Given python/pyo3/Cargo.toml, when it is parsed, then crate-type is ["cdylib"], pyo3 has an
// exact version pin with feature extension-module, and the abi3 feature gives abi3-py311, and the lint tables equal the
// root lint tables.
#[test]
fn pyo3_package_manifest_is_pinned_and_linted() -> Outcome {
    let manifest = read(&package().join("Cargo.toml"))?;
    let lib = table(&manifest, "[lib]");
    assert!(
        lib.contains(&"crate-type = [\"cdylib\"]".to_owned()),
        "{lib:?}"
    );
    let dependencies = table(&manifest, "[dependencies]");
    let pyo3 = dependencies
        .iter()
        .find(|line| line.starts_with("pyo3 "))
        .ok_or("no pyo3 dependency")?;
    assert!(
        pyo3.contains("version = \"="),
        "pyo3 is not pinned exactly: {pyo3}"
    );
    let features = table(&manifest, "[features]");
    assert!(
        features.contains(&"abi3 = [\"pyo3/abi3-py311\"]".to_owned()),
        "{features:?}"
    );
    assert!(
        features.contains(&"default = [\"abi3\"]".to_owned()),
        "{features:?}"
    );
    assert!(pyo3.contains("\"extension-module\""), "{pyo3}");
    assert!(
        dependencies
            .iter()
            .any(|line| line.starts_with("ricemath-conv = { path = \"../..\"")),
        "no path dependency on the crate: {dependencies:?}"
    );
    let root_manifest = read(&root().join("Cargo.toml"))?;
    for (ours, theirs) in [
        ("[workspace.lints.rust]", "[workspace.lints.rust]"),
        ("[workspace.lints.clippy]", "[workspace.lints.clippy]"),
    ] {
        let copy = table(&manifest, ours);
        assert!(!copy.is_empty(), "{ours} is empty");
        assert_eq!(
            copy,
            table(&root_manifest, theirs),
            "{ours} differs from {theirs}"
        );
    }
    assert!(
        package().join("Cargo.lock").is_file(),
        "the package has no Cargo.lock"
    );
    Ok(())
}

// Given the source tree, when the pyo3 package source is searched, then it contains no `unsafe`
// block and no numpy dependency.
#[test]
fn no_unsafe_and_no_numpy() -> Outcome {
    let mut sources = Vec::new();
    for entry in fs::read_dir(package().join("src"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "rs") {
            sources.push(path);
        }
    }
    assert!(!sources.is_empty(), "no source file");
    for path in sources {
        let text = read(&path)?;
        for word in ["unsafe {", "unsafe fn", "unsafe impl", "unsafe extern"] {
            assert!(!text.contains(word), "{} holds `{word}`", path.display());
        }
        assert!(text.contains("#![forbid(unsafe_code)]") || !path.ends_with("lib.rs"));
    }
    for name in ["Cargo.toml", "Cargo.lock"] {
        let text = read(&package().join(name))?;
        assert!(!text.to_lowercase().contains("numpy"), "{name} names numpy");
    }
    Ok(())
}

fn python_check(source: &str) -> Outcome {
    let started = std::time::Instant::now();
    let output = Command::new("python3")
        .arg("-c")
        .arg(source)
        .env("PYTHONPATH", root().join("python"))
        .current_dir(root())
        .output()?;
    assert!(
        started.elapsed().as_secs() < 60,
        "Python check exceeded one minute"
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let wheel_python = root().join("target/wheel-venv/bin/python");
    if wheel_python.is_file() {
        let wheel = Command::new(wheel_python)
            .arg("-I")
            .arg("-c")
            .arg(source)
            .current_dir(root())
            .output()?;
        assert!(
            wheel.status.success(),
            "{}",
            String::from_utf8_lossy(&wheel.stderr)
        );
    }
    Ok(())
}

// Given the authoritative header, when exports are checked, then none is silently omitted.
#[test]
fn python_header_coverage() -> Outcome {
    python_check(
        r"
import re
from pathlib import Path
import pyrmathconv as rc
from pyrmathconv import _native
names = set(re.findall(r'\brm_conv_(\w+)\(', Path('capi/include/ricemath_conv.h').read_text()))
internal = {name.removeprefix('rm_conv_') for name in _native.FIXED}
# The ratio and integer forms of Python come with their own task.
names = {n for n in names if not (n.endswith(('_ratio', '_i64')) and n.rsplit('_', 1)[0] in names)}
assert internal == {'error_kind','error_kind_name','version'}
assert names <= set(rc.__all__) | internal, names - set(rc.__all__) - internal
assert _native.load().rm_conv_error_kind(0) == 0
assert _native.load().rm_conv_error_kind_name(0)
assert _native.load().rm_conv_version()
for name in ('exact_scratch_len', 'output_len_3d', 'u_work_len', 'u3_work_len'):
    assert callable(getattr(rc, name))
assert rc.exact_scratch_len(2, 2) > 0
assert rc.output_len_3d((1, 2, 2), (1, 1, 1), 0) == 4
assert rc.u3_work_len((1, 2, 2), (1, 1, 1), 0) > 0
assert rc.u_work_len(2, 2, 0) > 0
",
    )
}

// Given independent errors, when all uncertainty adapters run, then value bits and zeros agree.
#[test]
fn python_uncertainty_parity() -> Outcome {
    python_check(
        r"
import array
import pyrmathconv as rc
from pyrmathconv._transforms import LINEAR, NONLINEAR
for suffix, code in (('', 'd'), ('_f32', 'f')):
    for name in (*LINEAR, *NONLINEAR):
        fn = getattr(rc, name + suffix)
        x, k = [1., 2., 3., 1.], [1., .25]
        args = dict(k=k)
        args['y' if name in NONLINEAR else 'x'] = x
        if name in LINEAR and not name.startswith('circular'):
            args['mode'] = 0
        if name == 'convolve_3d':
            args.update(shape=[1,1,4], k_shape=[1,1,2])
        if name == 'wiener_deconvolve': args['snr'] = 10.
        if name == 'wiener_deconvolve_nsr': args['nsr'] = [.1] * len(args['y'])
        if name == 'tikhonov_gcv': args['lambda_'] = .1
        if name.startswith(('fft', 'oa')) or name in NONLINEAR:
            args['scratch'] = array.array(code, [0.]) * 64
        if name != 'tikhonov_gcv':
            n = 5 if name in LINEAR and not name.startswith('circular') else 4
            args['out'] = array.array(code, [0.]) * n
        result = fn(**args)
        bits = args['out'].tobytes() if 'out' in args else array.array(code,[result]).tobytes()
        measured, sd = fn(**args, std_dev=.01)
        assert array.array(code,[result]).tobytes() == array.array(code,[measured]).tobytes(), name
        assert bits == (args['out'].tobytes() if 'out' in args else array.array(code,[measured]).tobytes()), name
        assert all(v >= 0 for v in (sd if isinstance(sd,list) else [sd]))
        _, zero = fn(**args, std_dev=0.)
        assert all(v == 0 for v in (zero if isinstance(zero,list) else [zero])), name
        fn(**args, std_dev=[.01] * len(x))
",
    )
}

// Given malformed uncertainties, when called, then errors name std_dev before output writes.
#[test]
fn python_invalid_uncertainty() -> Outcome {
    python_check(
        r"
import array
import pyrmathconv as rc
from pyrmathconv._transforms import LINEAR, NONLINEAR
for name in (*LINEAR, *NONLINEAR):
    args = dict(k=[1.])
    args['y' if name in NONLINEAR else 'x'] = [1.,2.]
    if name in LINEAR and not name.startswith('circular'): args['mode'] = 0
    if name == 'convolve_3d': args.update(shape=[1,1,2], k_shape=[1,1,1])
    if name == 'wiener_deconvolve': args['snr'] = 10.
    if name == 'wiener_deconvolve_nsr': args['nsr'] = [.1] * len(args['y'])
    if name == 'tikhonov_gcv': args['lambda_'] = .1
    if name.startswith(('fft','oa')) or name in NONLINEAR: args['scratch'] = array.array('d',[0.])*32
    if name != 'tikhonov_gcv': args['out'] = array.array('d',[99.])*2
    for bad in (-1., float('nan'), float('inf'), [], [1.,2.,3.]):
        try: getattr(rc,name)(**args, std_dev=bad)
        except ValueError as e: assert 'std_dev' in str(e), (name,e)
        else: raise AssertionError(name)
",
    )
}

// Given generated Rust fixtures, when Python replays both precisions, then bounds and errors agree.
#[test]
fn python_fixture_parity() -> Outcome {
    python_check(
        r"
import array, math, sys
from pathlib import Path
import pyrmathconv as rc
from pyrmathconv._transforms import LINEAR
for suffix, code, eps, tiny in (('', 'd', 2**-52, sys.float_info.min), ('_f32', 'f', 2**-23, 2**-126)):
    path = 'tests/fixtures/values' + suffix + '.tsv'
    count = 0
    def vector(v): return [] if v == 'empty' else [float(a) for a in v.split(',')]
    for line in Path(path).read_text().splitlines():
        if line.startswith('#') or not line: continue
        fn, case, kind, mode, param, x, k, out, error, expected, tol, scale, xr = line.split('\t')
        if fn not in (*LINEAR, 'wiener_deconvolve'): continue
        if kind == 'c' and fn not in LINEAR: continue
        def samples(v):
            flat = vector(v)
            return flat if kind == 'r' else [complex(*flat[i:i+2]) for i in range(0,len(flat),2)]
        args = dict(k=samples(k), out=array.array(code,[0.])*(int(out)*(2 if kind == 'c' else 1)))
        args['y' if fn == 'wiener_deconvolve' else 'x'] = samples(x)
        if fn in LINEAR and not fn.startswith('circular'):
            args['mode'] = {'full':0, 'same':1, 'valid':2}[mode]
        if fn == 'wiener_deconvolve': args['snr'] = float(param)
        if fn.startswith(('fft','oa')) or fn == 'wiener_deconvolve':
            args['scratch'] = array.array(code,[0.]) * (16 * (len(vector(x))+len(vector(k))+1))
        try: n = getattr(rc,fn+suffix)(**args)
        except ValueError as e:
            assert error != '-' and error.split(':')[-1] == e.name, (fn,case,error,str(e))
            count += 1
            continue
        assert error == '-', (fn,case,error)
        want = samples(expected)
        assert n == len(want), (fn,case,n,len(want))
        scales = vector(scale)
        factor = float(tol.split(':')[1])
        finite = []
        actual = (list(args['out']) if kind == 'r' else
                  [complex(*args['out'][i:i+2]) for i in range(0,2*n,2)])
        for i, (a,b) in enumerate(zip(actual,want)):
            if math.isnan(abs(b)): assert math.isnan(abs(a)), (fn,case)
            elif math.isinf(abs(b)):
                assert (a == b if kind == 'r' else not math.isfinite(abs(a))), (fn,case)
            elif tol.startswith('elem:'):
                assert abs(a-b) <= factor*(eps*scales[i]+tiny), (fn,case,i)
            else: finite.append(abs(a-b))
        if tol.startswith('norm:'):
            assert math.hypot(*finite) <= factor*(eps*scales[0]+tiny), (fn,case)
        count += 1
    assert count > 100, count
assert rc.convolve_exact([2**60,-1], [3,2]) == [3*2**60,2**61-3,-2]
for shape in ((1,1,2),(1,2,1),(2,1,1)):
    out = array.array('d',[0.])*2
    assert rc.convolve_3d([1.,2.],shape,[3.],(1,1,1),0,out) == 2
    assert list(out) == [3.,6.]
    assert rc.circular_convolve_3d([1.,2.],shape,[3.],(1,1,1),out) == 2
",
    )
}

// Given exact linear and seeded nonlinear references, when propagated, then covariance agrees.
#[test]
fn python_propagation_references() -> Outcome {
    python_check(
        r"
import array, math, random, statistics
import pyrmathconv as rc
out = array.array('d',[0.])*3
_, sd = rc.convolve([2.,3.],[4.,5.],0,out,std_dev=[.1,.2],std_dev_k=[.3,.4])
expected = [0.,0.,0.]
for i,x in enumerate([2.,3.]):
    for j,k in enumerate([4.,5.]):
        sx,sk = [.1,.2][i],[.3,.4][j]
        expected[i+j] += (sx*k)**2+(x*sk)**2+(sx*sk)**2
assert all(abs(a*a-b)<1e-14 for a,b in zip(sd,expected))
for name in ('convolve','correlate','fftconvolve','fftcorrelate','oaconvolve','oacorrelate','circular_convolve','circular_correlate','convolve_3d'):
    args = dict(x=[2+3j], k=[4+5j], out=array.array('d',[0.,0.]))
    if not name.startswith('circular'): args['mode']=0
    if name.startswith(('fft','oa')): args['scratch']=array.array('d',[0.])*16
    if name == 'convolve_3d': args.update(shape=[1,1,1], k_shape=[1,1,1])
    fn = getattr(rc,name)
    fn(**args)
    bits = args['out'].tobytes()
    _, u = fn(**args,std_dev={'real':.1,'imag':.2},std_dev_k={'real':.3,'imag':.4})
    assert bits == args['out'].tobytes()
    sign = -1 if 'correlate' in name else 1
    z = (2+3j)*(4+sign*5j)
    assert abs(complex(*args['out'])-z)<1e-12
    vr = .01*(16+.09)+.04*(25+.16)+4*.09+9*.16
    vi = .01*(25+.16)+.04*(16+.09)+4*.16+9*.09
    cov = sign*(.01-.04)*4*5+2*3*(.09-.16)
    assert abs(u.real[0]**2-vr)<1e-12
    assert abs(u.imag[0]**2-vi)<1e-12
    assert abs(u.covariance[0]-cov)<1e-12
    a,p = u.amplitude_phase([z])
    assert a[0]>0 and p[0]>0
    try: u.amplitude_phase([0j])
    except ValueError: pass
    else: raise AssertionError('zero phase must be rejected')
    _, zero = fn(**args,std_dev=0)
    assert zero.real == zero.imag == zero.covariance == [0.]
    for invalid in ({'real': -1., 'imag': 0.}, {'real': [1.,2.], 'imag': 0.},
                    {'real': 0., 'imag': float('nan')}, {'real': 0.}):
        try: fn(**args, std_dev=invalid)
        except ValueError as e: assert 'std_dev' in str(e)
        else: raise AssertionError('complex std_dev accepted')
    single_args = dict(args, out=array.array('f',[0.,0.]))
    if 'scratch' in args: single_args['scratch'] = array.array('f',[0.])*16
    fn32 = getattr(rc,name+'_f32')
    fn32(**single_args)
    bits32 = single_args['out'].tobytes()
    _, u32 = fn32(**single_args,std_dev={'real':.1,'imag':.2},
                 std_dev_k={'real':.3,'imag':.4})
    assert bits32 == single_args['out'].tobytes()
    assert abs(u32.real[0]**2-vr)<1e-6
    assert abs(u32.imag[0]**2-vi)<1e-6
    assert abs(u32.covariance[0]-cov)<1e-6
# GCV is quadratic: compare its first-derivative uncertainty with small Gaussian perturbations.
rng = random.Random(90210)
y, k = [1.,2.,3.,1.], [1.,.25]
scratch = array.array('d',[0.])*64
score, uncertainty = rc.tikhonov_gcv(y,k,.1,scratch,std_dev=1e-4)
samples = [rc.tikhonov_gcv([v+rng.gauss(0,1e-4) for v in y],k,.1,scratch) for _ in range(1500)]
assert abs(statistics.stdev(samples)/uncertainty-1)<.08
",
    )
}

// Given the public user page, when its example executes, then it documents and prints uncertainty.
#[test]
fn python_documented_api() -> Outcome {
    python_check(
        r"
from pathlib import Path
from pyrmathconv._transforms import LINEAR, NONLINEAR
page = Path('docs/pages/python.md').read_text()
for name in (*LINEAR,*NONLINEAR,'convolve_exact','circular_convolve_3d','convolve_3d_u'):
    assert '`'+name+'`' in page, name
assert 'Independent sample errors' in page
assert 'first-derivative propagation for nonlinear functions' in page
exec(page.split('```python\n')[1].split('```')[0])
import runpy
runpy.run_path('python/examples/complex_uncertainty.py')
",
    )
}

// Given concurrent importers, when optional uncertainty calls run, then results stay isolated.
#[test]
fn python_completion_guardrails() -> Outcome {
    python_check(
        r"
import array, importlib
from concurrent.futures import ThreadPoolExecutor
import pyrmathconv as rc
for name in ('_native','_errors','_functions','_transforms'):
    importlib.import_module('pyrmathconv.'+name)
def run(i):
    out = array.array('d',[0.])*3
    n, sd = rc.convolve([float(i),2.],[3.,4.],0,out,std_dev=.1,std_dev_k=.2)
    return n, out.tobytes(), sd
try:
    rc.convolve_3d([1.],(1,1,1),[2.],(1,1,1),0,array.array('d'),std_dev=.1)
except rc.ConvError as error:
    assert error.name == 'out'
else:
    raise AssertionError('public ConvError hierarchy was not used')
expected = [run(i) for i in range(24)]
with ThreadPoolExecutor(max_workers=4) as pool:
    assert list(pool.map(run, range(24))) == expected
",
    )
}
