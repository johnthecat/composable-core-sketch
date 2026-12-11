# truapi-host-provider-wallet-mock

A `Wallet` provider that simulates a wallet on a paired phone. It depends on `truapi` without its `runtime` feature, so
never on the core. A native host crate that links it carries its exports into its library, and a web host imports it as
the npm package [`@parity/truapi-host-provider-wallet-mock`](../../../js/packages/README.md).

## Look at

- [`src/lib.rs`](src/lib.rs): the whole provider. It exports a `MockPhone`, whose `wallet()` is the `Wallet` a host
  passes to the core, and whose other methods act as the user holding the phone.

## Tests

[`src/tests.rs`](src/tests.rs): the phone answers each request as it was last told, and never answers when unreachable.
A signature binds the payload to the account. Signing with an account it does not hold fails. An added account is pushed
to the last listener given.

## Next

- [@sketch/host-app-web](../../../apps/host-app-web/README.md), whose tracking wallet wraps it.
