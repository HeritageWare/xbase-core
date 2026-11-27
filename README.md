# xBase core

Shared storage primitives for HeritageWare xBase projects.

`RecordArea` validates the exact byte length of an already identified fixed-width record region and iterates borrowed records in physical order. It retains every byte, including the leading status byte. Product readers own their header and field descriptors, footer rules, deletion and visibility semantics, and memo, index, and locking profiles.

The initial consumers target the fixed-width Visual FoxPro DBF profile and the non-memo dBASE III DOS profile. Shared behavior here is limited to record slicing, with specification-derived product layouts and independently authored synthetic coverage. Consult each consumer for its supported formats and evidence.

## Build and test

```sh
cargo build --locked
cargo test --locked
```

See the [compatibility policy](https://github.com/heritageware/foundation/blob/main/COMPATIBILITY.md) and [conformance plan](https://github.com/heritageware/foundation/blob/main/CONFORMANCE.md).

Original code is licensed under [Apache-2.0](LICENSE). Original prose is licensed under [CC BY 4.0](LICENSE-DOCS).
