# truapi

The product protocol that products speak to the core, the extension points the core defines, and, behind the default
`runtime` feature, the core.

- **The protocol**: one trait per service with the payloads its methods carry, and the frame layout both sides share.
- **The extension points**: everything a host supplies to the core, one module each. They name protocol types where they
  carry protocol data, such as the wallet's `ProductAccount` and `HostSignRawRequest`, and the core passes those types
  through. They build without `runtime`, so a provider depends on this crate without linking the core.
- **The core**: it serves the protocol to each product over the extension points the host passes in. A native host links
  it; a web host imports it as the npm package `@parity/truapi-host` ([js/packages](../../../js/packages/README.md)).

The UniFFI exports sit behind the `uniffi` feature, which `runtime` enables and a provider turns on. The product SDK
uses this crate only for its Rust types and leaves it off, so its WASM module carries none of them.

## Look at

1. [`src/api.rs`](src/api.rs): the services and their trait ids.
2. [`src/api/signing.rs`](src/api/signing.rs): a method with its wire id and payload types. Its doc says why it exists.
3. [`src/frame.rs`](src/frame.rs): the frame layout both sides share.
4. [`src/dispatch.rs`](src/dispatch.rs): the method table the core serves, which `#[wire_trait]` fills from each trait.
5. [`src/notifier.rs`](src/notifier.rs): the RFC's example, and the whole pattern: a trait with
   `#[uniffi::export(with_foreign)]` that fails with the protocol's error, which has `Unknown { reason }` and
   `From<uniffi::UnexpectedUniFFICallbackError>`.
6. [`src/wallet.rs`](src/wallet.rs): an extension point that names protocol types, declares its own error where the
   protocol has none to reuse, and pushes changes to a listener.
7. [`src/storage.rs`](src/storage.rs) and [`src/confirmation.rs`](src/confirmation.rs): required extension points with
   no provider.
8. [`src/product.rs`](src/product.rs): what a host passes for each product it frames.
9. [`src/runtime.rs`](src/runtime.rs): `HostRuntime`. `HostRuntime::new` takes the extension points, and
   `product_runtime` hands out one `ProductRuntime` per product.
10. [`src/runtime/product_runtime.rs`](src/runtime/product_runtime.rs): `ProductRuntime`, which takes the product's
    frames, routes each by its wire pair to the method that serves it, and drops the calls still in flight when it is
    dropped. Natively the calls run on one executor thread that every host runtime shares; on the web, on the page's
    thread.
11. [`src/runtime/services.rs`](src/runtime/services.rs): each protocol method, served over the extension points.
12. [`src/runtime/accounts.rs`](src/runtime/accounts.rs): the wallet's account changes fanned out to every subscription;
    see [pushed changes](#pushed-changes).

Each extension point is a UniFFI foreign trait, so every host implements it in its own language from generated bindings:
Swift and Kotlin from `uniffi-bindgen`, TypeScript from uniffi-bindgen-react-native. Nothing here is written per
platform.

## Pushed changes

As truapi does for the theme (`current_theme()` plus `notify_theme_changed` into its `NativeEventBus`), the wallet has a
plain read, `accounts()`, and pushes each change to an `AccountsListener`. The core hands its listener to the wallet
once, through `Wallet::set_accounts_listener`, when it is built. Its listener, the `AccountsBus` in
[`src/runtime/accounts.rs`](src/runtime/accounts.rs), fans each change out to every product subscription, which starts
with the current list. Nothing stays pending in the wallet.

A wrapper that wants to see the changes gives the inner wallet its own listener and forwards to the core's. The tracking
wallets in TypeScript, Swift and Kotlin do this. The listener is set through a trait method, not at provider
construction, because the core does not exist yet when a provider is built.

## The contract an implementation keeps

Natively the core runs every product call on one executor thread that all host runtimes share; on the web everything
runs on the page's one thread. Blocking that thread stalls every product. So:

- An async method may stay pending as long as it needs, but it suspends rather than blocks. Swift, Kotlin and TypeScript
  implementations suspend naturally; the rule chiefly binds Rust ones.
- A sync method, such as a listener's notification, `set_<value>_listener` or `FrameSink::emit_frame`, returns at once.
- An implementation never holds a lock across an `.await`, and never waits on the core from inside a call the core made.

When the core drops a call, a Swift or Kotlin implementation's task is cancelled, and a TypeScript implementation's
`AbortSignal` aborts; one that ignores the signal runs on and its result is discarded.

## Tests

- [`src/frame/tests.rs`](src/frame/tests.rs) checks the frame layout byte by byte.
- [`src/runtime/tests.rs`](src/runtime/tests.rs) drives the core by frames and checks that:
  - a confirmed signature reaches the wallet with the product's payload;
  - a refused confirmation is `Denied` before the wallet signs;
  - an unknown account fails before the user is asked;
  - no wallet is `Unsupported`;
  - a notifier refusal reaches the product;
  - dropping the product runtime drops a call still in flight;
  - a subscription sends the current list and each pushed change, and nothing after it stops.

## Next

- [truapi-macros](../truapi-macros/README.md), for what `#[wire_trait]` writes.
- [truapi-host-provider-wallet-mock](../truapi-host-provider-wallet-mock/README.md), a provider of this crate's
  `Wallet`.
- [product-sdk](../product-sdk/README.md), the product side, which builds a product's frames from the protocol.
