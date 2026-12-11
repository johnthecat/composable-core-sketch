# truapi-host-provider-notifier-log

A `Notifier` provider that writes each notice to the log: the provider crate of the RFC's example, and the demo's second
provider. It depends on `truapi` without the core. A web host imports it as the npm package
[`@parity/truapi-host-provider-notifier-log`](../../../js/packages/README.md).

## Look at

- [`src/lib.rs`](src/lib.rs): the whole provider. `log_notifier` hands it to every host as a `Notifier`, writing each
  notice as one line to standard output natively and to the console on the web.

## Tests

[`src/tests.rs`](src/tests.rs): a notice becomes one log line, and an empty one is refused.

## Next

- [@sketch/host-app-web](../../../apps/host-app-web/README.md), which wraps it to show each notice on the page.
