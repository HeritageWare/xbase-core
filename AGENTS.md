# Repository instructions

Write all public work in English. Follow the [Foundation instructions](https://github.com/heritageware/foundation/blob/main/AGENTS.md) and [compatibility policy](https://github.com/heritageware/foundation/blob/main/COMPATIBILITY.md).

Potential shared primitives include fixed-width values, encoding, DBF readers and diagnostics. Adopt a primitive only after its behavior is understood in the dialects that use it. Version memo, index and locking semantics per product where they differ.

Cite the exact reference profile and evidence behind each compatibility assertion. Keep proprietary artifacts outside the repository and document public fixture rights. Prefer safe Rust, deterministic tests, explicit file layout and encodings, and bounded parsing.
