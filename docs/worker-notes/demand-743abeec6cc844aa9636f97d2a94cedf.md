Port the method selection, overlap-add, and automatic Go APIs from the repository Rust formulas.
Write table-driven fixture and behavior tests first, then preserve Rust validation and arithmetic order.
Restrict implementation edits to the six assigned Go files; run focused tests and the declared project gate.
Tests for overlap-add replays, arithmetic equality, auto dispatch, locality and layout are written first; checking the expected missing-symbol failure before implementing the APIs. The cost API int/uint inconsistency is pending clarification.
