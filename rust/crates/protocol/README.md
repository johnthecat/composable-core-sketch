# protocol

The product protocol that products speak to the core: one trait per service with the payloads its methods carry, and the
frame layout both sides share. A product and the core depend on it; nothing else does. The extension points never see
it: the core translates between its payloads and their types.

## Look at

1. [`src/api.rs`](src/api.rs): the services and their trait ids.
2. [`src/api/signing.rs`](src/api/signing.rs): a method with its wire id and payload types. Its doc says why it exists.
3. [`src/frame.rs`](src/frame.rs): the frame layout both sides share.
4. [`src/dispatch.rs`](src/dispatch.rs): the method table the core serves, which `#[wire_trait]` fills from each
   trait.

## Tests

[`src/frame/tests.rs`](src/frame/tests.rs) checks the frame layout byte by byte.

## Next

- [protocol-macros](../protocol-macros/README.md), for what `#[wire_trait]` writes.
- [host-runtime](../host-runtime/README.md), the core, which serves the protocol.
- [product-sdk](../product-sdk/README.md), the product side, which builds a product's frames from it.
