# Testing

The record bytes embedded in the unit tests were independently authored for this project and are covered by the repository's Apache-2.0 code license. They exercise physical record order and byte fidelity, empty regions, truncation, extra bytes, zero width, and arithmetic overflow. They are implementation-only cases for the shared storage primitive. Dialect evidence is maintained in the product repositories.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```
