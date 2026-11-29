# Testing

The unit tests use independently authored synthetic bytes under the repository's Apache-2.0 code license.

- Record tests exercise physical order, byte fidelity, exact lengths, zero width, and arithmetic overflow.
- Field tests cover borrowed and out-of-bounds spans, padding at boundary widths, lossless decimal parsing, rounding and overflow, logical markers, and calendar dates.
- Header tests cover the six named markers, all 256 version-byte round trips, record status bytes, and checked dimensions.
- Bitmap tests cover exact byte lengths, bit order across byte boundaries, out-of-range reads and writes, and preservation of neighboring and padding bits.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

## Profile evidence

The cases below check shared storage behavior against published format descriptions and the corresponding HeritageWare implementations. This is specification-derived and synthetic evidence. Original-runtime interoperability remains to be verified for these primitives.

| Profile | Shared cases and evidence |
| --- | --- |
| DOS dBASE II `0x02` and DOS dBASE III 1.00 `0x03` / `0x83` | Character bytes and space padding, decimal fields, logical markers, record status, and version classification. Calendar date validation applies to the dBASE III date field. [Published DBF layout](https://www.clicketyclick.dk/databases/xbase/format/dbf.html) · [dBASE III profile](https://github.com/heritageware/heritage-dbase/blob/main/specs/dbase3-dbf.md) |
| CA-Clipper 5.2e DOS DBFNTX `0x03` / `0x83` | The field cases cover decimal spellings, logical markers, and eight-digit Gregorian dates. The Clipper reader supplies its own defaults for blank values, empty dates, and unspecified logical markers. [Published DBF layout](https://www.clicketyclick.dk/databases/xbase/format/dbf.html) |
| Visual FoxPro 9.0 SP2 fixed-width `0x30` / `0x31` | Fixed-width field slices, logical markers, record status, and least-significant-bit-first null flags follow the fixed-width DBF reader. `0x32` is covered by version classification. [VFP DBF profile](https://github.com/heritageware/heritage-foxpro/blob/main/research/vfp-dbf-profile.md) · [Table File Structure](https://github.com/VFPX/HelpFile/blob/b911ff18b06f421ece242c1d4dfa9fb140864a4a/sources/dv_foxhelp/html/465e7a94-51b7-4e0c-98f9-432864fe5bcc.htm) |

The numeric helper operates on plain ASCII decimal fields. Dialect-specific exponent notation, overflow markers, and runtime coercions belong to the product profile.
