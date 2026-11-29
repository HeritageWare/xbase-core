# xBase core

Shared storage primitives for HeritageWare xBase projects. The crate uses Rust 1.91 and has zero external dependencies.

- `records` provides `RecordArea` and `RecordAreaError` for validating and traversing an exact physical record region. Iteration borrows records in storage order and retains every byte, including the status byte.
- `fields` provides bounded borrowing through `FieldSlice`, byte padding and trimming, exact ASCII decimal validation and formatting, logical byte conversion, and Gregorian `YYYYMMDD` validation. Numeric formatting right-aligns the result, rounds ties away from zero, and reports width overflow.
- `header` classifies dBASE II, dBASE III and Visual FoxPro version bytes, recognizes the active and deleted record marks, and checks record width and count multiplication. Unclassified version bytes retain their original value.
- `nulls` reads and writes individual bits in Visual FoxPro `_NullFlags` storage for DBF and related tables such as SCX, VCX, and PJX. Readers can borrow a bitmap immutably, and writers can update a borrowed mutable slice.

Product readers own descriptor layout, code pages, blank-value conventions, visibility, footers, and memo, index, and locking rules. Version classification is a byte-level operation. For variable-length Visual FoxPro tables, the format profile supplies the bitmap layout and bit assignments. [Shared storage boundary](https://github.com/heritageware/foundation/blob/main/adr/0002-xbase-record-boundary.md) · [Profile evidence](TESTING.md#profile-evidence)

## Build and test

```sh
cargo build --locked
cargo test --locked
```

See the [compatibility policy](https://github.com/heritageware/foundation/blob/main/COMPATIBILITY.md) and [conformance plan](https://github.com/heritageware/foundation/blob/main/CONFORMANCE.md).

Original code is licensed under [Apache-2.0](LICENSE). Original prose is licensed under [CC BY 4.0](LICENSE-DOCS).
