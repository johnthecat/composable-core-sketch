# host-app-native

A native host's own crate, as the RFC's "iOS and Android hosts" section describes. It links the core and the providers
the host uses into one library. It builds as a static library for the [Swift
app](../host-app-swift/README.md) and a dynamic one for the [Kotlin app](../host-app-kotlin/README.md).

Each crate it links keeps its own UniFFI namespace, so the library carries:

- the core's exports, `HostRuntime` included;
- the providers' exports (`MockPhone`, `log_notifier`);
- the product SDK's exports, for the app's demo product ([product-sdk](../../rust/crates/product-sdk/README.md)).

The crate adds no export of its own. A web host links nothing: it imports the same crates as
[npm packages](../../js/packages/README.md). See "The crates compose two ways" in
[docs/departures-from-the-rfc.md](../../docs/departures-from-the-rfc.md).

## Look at

1. [`src/lib.rs`](src/lib.rs): the crates the library links.
2. [`scripts/native-bindings.sh`](../../scripts/native-bindings.sh): the library build and its bindings for one app.
