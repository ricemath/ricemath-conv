import RiceMathConv

do {
    let x: [Double] = [1, 2, 3, 4]
    let k: [Double] = [0.5, 0.25]
    var out = [Double](repeating: 0, count: try outputLen(nx: x.count, nk: k.count, mode: 0))
    let written = try convolve(x: x, k: k, out: &out)
    print(written, out)
    _ = try outputLen(nx: 4, nk: 2, mode: 99)
} catch let error as ConvError {
    print(error.kind, error.field)
    print(error.reason)
} catch {
    print(error)
}
