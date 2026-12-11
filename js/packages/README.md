# npm packages

One npm package per crate a web host runs. Each holds its crate's WASM module and TypeScript bindings, so a TypeScript
project imports the packages and composes them like any others, with no Rust and no generated code of its own.
[@sketch/host-app-web](../../apps/host-app-web/README.md) is such a project.

| Package                                     | Crate                                                                                                | Exports                                                                          |
| ------------------------------------------- | ---------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `@parity/truapi-host`                       | [`truapi`](../../rust/crates/truapi/README.md)                                                       | `HostRuntime`, `ProductRuntime`, every extension point with its errors and types |
| `@parity/truapi-host-provider-wallet-mock`  | [`truapi-host-provider-wallet-mock`](../../rust/crates/truapi-host-provider-wallet-mock/README.md)   | `MockPhone`, `PhoneDecision`                                                     |
| `@parity/truapi-host-provider-notifier-log` | [`truapi-host-provider-notifier-log`](../../rust/crates/truapi-host-provider-notifier-log/README.md) | `logNotifier`                                                                    |
| `@sketch/product-sdk`                       | [`product-sdk`](../../rust/crates/product-sdk/README.md)                                             | the frame builders, `describeFrame`, `ReceivedFrame`, `FrameLeg`, `FrameError`   |

```ts
import { logNotifier } from "@parity/truapi-host-provider-notifier-log";
import { MockPhone } from "@parity/truapi-host-provider-wallet-mock";
import { HostRuntime } from "@parity/truapi-host";

const phone = new MockPhone(500);
const runtime = new HostRuntime(storage, confirmation, phone.wallet(), logNotifier());
```

Each provider package names the exact `@parity/truapi-host` version it was built against as a peer dependency, so a
mismatched pair fails at install.

Importing a package loads its WASM module. A provider's objects go straight into the core, or into host code that wraps
them, whichever package built them.

## How a package is built

A package is `package.json`, whose `crate` names the crate it is built from, `tsconfig.json`, and `src/index.ts`, which
picks the modules it exports. `make packages` runs [`scripts/build-package.mjs`](../../scripts/build-package.mjs) on
each: uniffi-bindgen-react-native builds the crate for wasm32 and writes its bindings, then `dist/` gets the bundle, the
`.wasm` and the type declarations. Neither the bindings nor `dist/` are committed.

Each module links its own copy of UniFFI and the crates the others share, so the four modules come to about 690 KB,
while one binary holding all four crates is about 310 KB. `truapi`'s UniFFI exports sit behind its opt-in `uniffi`
feature, which the product SDK leaves off, so the product SDK's module carries none of them. The script also fixes the
generated bindings in two places so that objects pass between modules; it says how.
