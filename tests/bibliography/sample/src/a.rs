/// Adds one.
///
/// # References
///
/// Kind: definition. Method notes: `docs/methods/a.md#alpha`.
pub fn alpha(x: u32) -> u32 {
    x + 1
}

/// Adds two.
///
/// # References
///
/// Kind: algorithm. Method notes: `docs/methods/a.md#beta`.
/// - `Smith` (2000), A method; role: algorithm; locator: missing; no source text was read.
///
/// Sources are incomplete: no source text was read.
#[must_use]
pub fn beta(x: u32) -> u32 {
    x + 2
}

/// Adds one to a slice.
///
/// # References
///
/// Same method as `alpha`.
pub fn alpha_u(x: u32) -> u32 {
    alpha(x)
}
