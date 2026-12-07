# protocol-macros

The protocol's wire attributes, `#[wire_trait]` and `#[wire]`. A proc macro needs a crate of its own, as truapi's need
`truapi-macros`; the protocol crate re-exports them and nothing else uses them.

## Look at

1. [`src/lib.rs`](src/lib.rs): what each attribute takes and writes.
2. [`src/method_table.rs`](src/method_table.rs): the method table `#[wire_trait]` writes from a protocol trait.

## Next

- [protocol](../protocol/README.md), the crate these attributes serve.
