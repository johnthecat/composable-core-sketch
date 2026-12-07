# npm packages

One npm package per crate a web host runs. Each holds its crate's WASM module and TypeScript bindings, so a TypeScript
project imports the packages and composes them like any others, with no Rust and no generated code of its own.
[@sketch/host-app-web](../../apps/host-app-web/README.md) is such a project.

| Package                              | Crate                                                                                  | Exports                                                                          |
| ------------------------------------ | -------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `@sketch/host-runtime`               | [`host-runtime`](../../rust/crates/host-runtime/README.md)                             | `HostRuntime`, `ProductRuntime`, every extension point with its errors and types |
| `@sketch/host-provider-wallet-mock`  | [`host-provider-wallet-mock`](../../rust/crates/host-provider-wallet-mock/README.md)   | `MockPhone`, `PhoneDecision`                                                     |
| `@sketch/host-provider-notifier-log` | [`host-provider-notifier-log`](../../rust/crates/host-provider-notifier-log/README.md) | `logNotifier`                                                                    |
| `@sketch/product-sdk`                | [`product-sdk`](../../rust/crates/product-sdk/README.md)                               | the frame builders, `describeFrame`, `ReceivedFrame`, `FrameLeg`, `FrameError`   |

```ts
import { logNotifier } from "@sketch/host-provider-notifier-log";
import { MockPhone } from "@sketch/host-provider-wallet-mock";
import { HostRuntime } from "@sketch/host-runtime";

const phone = new MockPhone(500);
const runtime = new HostRuntime(
  storage,
  confirmation,
  phone.wallet(),
  logNotifier(),
);
```

Importing a package loads its WASM module. A provider's objects go straight into the core, or into host code that wraps
them, whichever package built them.

## How a package is built

A package is `package.json`, named `@sketch/<crate>` after its crate, `tsconfig.json` and `src/index.ts`, which picks
the modules it exports. `make packages` runs [`scripts/build-package.mjs`](../../scripts/build-package.mjs) on each:
uniffi-bindgen-react-native builds the crate for wasm32 and writes its bindings, then `dist/` gets the bundle, the
`.wasm` and the type declarations. Neither the bindings nor `dist/` are committed.

Each module links its own copy of UniFFI and the crates the others share, so the four modules come to about 730 KB,
while one binary holding all four crates is about 310 KB. The script also fixes the generated bindings in two places so
that objects pass between modules; it says how.
