# host-runtime

The core. It serves the product protocol to each product over the extension points it defines in
[host-extension](../host-extension/README.md), which the host passes in. It depends on the protocol and on its extension
points, never on a provider. A native host links it; a web host imports it as the npm package `@sketch/host-runtime`
([js/packages](../../../js/packages/README.md)).

## Look at

1. [`src/lib.rs`](src/lib.rs): `HostRuntime`. `HostRuntime::new` takes the extension points, and `product_runtime`
   hands out one `ProductRuntime` per product.
2. [`src/product_runtime.rs`](src/product_runtime.rs): `ProductRuntime`, which takes the product's frames, routes each
   by its wire pair to the method that serves it, and drops the calls still in flight when it is dropped. Natively
   the calls run on one executor thread that every host runtime shares; on the web, on the page's thread.
3. [`src/services.rs`](src/services.rs): each protocol method, served over the extension points. It is the one place
   the protocol's payloads and the extension points' types meet: it translates between them.
4. [`src/accounts.rs`](src/accounts.rs): the wallet's account changes fanned out to every subscription; see
   [pushed changes](../host-extension/README.md#pushed-changes).

## Tests

[`src/tests.rs`](src/tests.rs) drives the core by frames and checks that:

- a confirmed signature reaches the wallet with the product's payload;
- a refused confirmation is `Denied` before the wallet signs;
- an unknown account fails before the user is asked;
- no wallet is `Unsupported`;
- a notifier refusal reaches the product;
- dropping the product runtime drops a call still in flight;
- a subscription sends the current list and each pushed change, and nothing after it stops.

## Next

- [host-extension](../host-extension/README.md), the extension points the core defines.
