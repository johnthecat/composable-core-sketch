# product-sdk

The product SDK: the product side's one adapter to the protocol, as the core is the host side's. The RFC leaves
products as they are: a product reaches the core only through protocol frames. This crate builds the request frames a
product sends, from the protocol's own types, and reads the frames the core sends back as text (`describe_frame`). A
product calls the SDK and never handles the protocol itself.

In the real stack this layer is [product-sdk](https://github.com/paritytech/product-sdk), whose host package wraps
truapi's generated TypeScript client, `@parity/truapi`. This crate is a small Rust version of that layer, covering
the sketch's protocol methods.

Each function is exported through UniFFI, which reaches the Swift, Kotlin and web apps alike. The native host crate
links it, and a web host imports it as the npm package [`@sketch/product-sdk`](../../../js/packages/README.md), so the
same SDK reaches every app's demo product.

## Look at

1. [`src/lib.rs`](src/lib.rs): one frame builder per protocol method, one for a subscription's stop, and
   `describe_frame`.

## Next

- [@sketch/host-app-web](../../../apps/host-app-web/README.md), whose demo product and composition test use it.
- [host-app-swift](../../../apps/host-app-swift/README.md) and [host-app-kotlin](../../../apps/host-app-kotlin/README.md),
  whose products use the same SDK.
