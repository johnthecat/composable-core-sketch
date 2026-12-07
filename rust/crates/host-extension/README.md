# host-extension

The extension points the core defines: everything a host supplies to the core, one module per extension point. They sit
in this crate rather than in the core so that a provider depends on them alone, never on the core. The core, every
provider and the host code depend on it; it depends on neither the core nor the protocol.

Each extension point carries only its own types: the wallet's `WalletAccount`, and the fixed-length `Bytes32` and
`Bytes64` in [`src/bytes.rs`](src/bytes.rs). The core translates between them and the protocol's payloads, so a provider never sees
the protocol.

## Look at

1. [`src/notifier.rs`](src/notifier.rs): the RFC's example, and the whole pattern: a trait with `#[extension_point]` and
   its error with `#[extension_error]`.
2. [`src/wallet.rs`](src/wallet.rs): an extension point that also pushes changes to a listener.
3. [`src/storage.rs`](src/storage.rs) and [`src/confirmation.rs`](src/confirmation.rs): required extension points with
   no provider.
4. [`src/product.rs`](src/product.rs): what a host passes for each product it frames.

Each extension point is a UniFFI foreign trait, so every host implements it in its own language from generated bindings:
Swift and Kotlin from `uniffi-bindgen`, TypeScript from uniffi-bindgen-react-native. Nothing here is written per
platform.

## Pushed changes

As truapi does for the theme (`current_theme()` plus `notify_theme_changed` into its `NativeEventBus`), the wallet has a
plain read, `accounts()`, and pushes each change to an `AccountsListener`. The core hands its listener to the wallet
once, through `Wallet::set_accounts_listener`, when it is built. Its listener, the `AccountsBus` in
[`host-runtime/src/accounts.rs`](../host-runtime/src/accounts.rs), fans each change out to every product subscription,
which starts with the current list. Nothing stays pending in the wallet.

A wrapper that wants to see the changes gives the inner wallet its own listener and forwards to the core's. The tracking
wallets in TypeScript, Swift and Kotlin do this. The listener is set through a trait method, not at provider
construction, because the core does not exist yet when a provider is built.

## The contract an implementation keeps

Natively the core runs every product call on one executor thread that all host runtimes share; on the web everything
runs on the page's one thread. Blocking that thread stalls every product. So:

- An async method may stay pending as long as it needs, but it suspends rather than blocks. Swift, Kotlin and
  TypeScript implementations suspend naturally; the rule chiefly binds Rust ones.
- A sync method, such as a listener's notification, `set_<value>_listener` or `FrameSink::emit_frame`, returns at once.
- An implementation never holds a lock across an `.await`, and never waits on the core from inside a call the core
  made.

When the core drops a call, a Swift or Kotlin implementation's task is cancelled, and a TypeScript implementation's
`AbortSignal` aborts; one that ignores the signal runs on and its result is discarded.

## Tests

[`src/wallet/tests.rs`](src/wallet/tests.rs) checks that an undeclared failure becomes `Unknown`, and that a declared
one keeps its message.

## Next

- [host-extension-macros](../host-extension-macros/README.md), for what `#[extension_point]` and `#[extension_error]`
  add.
- [host-provider-wallet-mock](../host-provider-wallet-mock/README.md), a provider of this crate's `Wallet`.
