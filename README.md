# Composable Core sketch

A small implementation of the [Composable Core RFC](https://github.com/paritytech/trinity-user-agents/pull/1958) on
truapi's architecture.

## What the sketch shows

- The RFC leaves products as they are: a product reaches the core only through protocol frames. So every host here
  plays a demo product that talks to the core through the same product SDK, which builds those frames from the
  protocol's own types.
- The core defines everything a host supplies to it as an extension point, in a crate of its own, `host-extension`:
  - `ProductStorage` and `UserConfirmation`, which every host passes;
  - `Wallet` and `Notifier`, which a host may leave out;
  - the `ProductContext` and `FrameSink` of each product it frames.
- A provider crate, host code around a provider, or host code alone implements each extension point. Host code that
  wraps the wallet provider sees every request the core sends it, with no status API in the core.
- The crates compose two ways:
  - natively, a host crate links the core and its providers into one library;
  - on the web, the core, each provider and the product SDK are npm packages, each with its own WASM module, and
    a TypeScript project composes them with no Rust of its own.
- Every host reaches the core through UniFFI alone:
  - Swift and Kotlin through `uniffi-bindgen`;
  - the web through [uniffi-bindgen-react-native](https://github.com/jhugman/uniffi-bindgen-react-native), which
    generates each package's TypeScript from its crate's WASM binary.

  No binding code is written per platform.

## How it fits together

```mermaid
flowchart LR
    product["<b>product</b><br/>each app's demo product"]
    sdk["<b>product-sdk</b><br/>builds and reads the frames"]
    protocol["<b>protocol</b><br/>truapi's services, payloads<br/>and frame layout"]

    subgraph runtime["the runtime"]
        core["<b>host-runtime</b> · the core<br/>serves the protocol"]
        extension["<b>host-extension</b><br/>the extension points the core defines:<br/>ProductStorage, UserConfirmation,<br/>Wallet, Notifier, FrameSink"]
    end

    providers["<b>providers</b><br/>host-provider-wallet-mock<br/>host-provider-notifier-log"]

    product -->|calls| sdk
    sdk -->|speaks| protocol
    core -->|serves| protocol
    core -->|calls| extension
    providers -->|implement| extension
```

An arrow points at what a crate depends on.

1. **The protocol** is truapi's. One adapter on each side speaks it: the product SDK for the product, the core for the
   host. Nothing else sees it, so a product calls the SDK and never handles frames.
2. **The core defines the extension points**, each with its own types. The core alone translates between the
   protocol's payloads and those types, in `host-runtime/src/services.rs`. The extension points sit in a crate of their
   own, `host-extension`, so that a provider can depend on them without depending on the core.
3. **Providers implement the extension points.** A provider depends on `host-extension` alone: it never sees the
   protocol or the core.

A host composes the pieces. It picks the providers, writes its own implementation or a wrapper where it wants one, and
passes them all to `HostRuntime`. Natively, `host-app-native` links the crates into one library for the Swift and Kotlin
apps. On the web, each crate is an npm package with its own WASM module, and the TypeScript app imports them.

## Packages

Open them in this order: from the protocol, through the core and the extension points it defines, to the providers. Each
README says what to look at in the package and, where it has tests, what they prove.

**Protocol and the product SDK**

- [`protocol`](rust/crates/protocol/README.md): the services products call, and the frame layout both sides share.
- [`protocol-macros`](rust/crates/protocol-macros/README.md): `#[wire_trait]` and `#[wire]`, which write the
  protocol's method tables.
- [`product-sdk`](rust/crates/product-sdk/README.md): the product side's adapter to the protocol, which every app's
  demo product calls.

**Runtime**

- [`host-runtime`](rust/crates/host-runtime/README.md): the core, serving the protocol over the extension points.
- [`host-extension`](rust/crates/host-extension/README.md): the extension points the core defines.
- [`host-extension-macros`](rust/crates/host-extension-macros/README.md): `#[extension_point]` and
  `#[extension_error]`, which hold each extension point to its contract.

**Providers**

- [`host-provider-wallet-mock`](rust/crates/host-provider-wallet-mock/README.md): a wallet on a simulated phone.
- [`host-provider-notifier-log`](rust/crates/host-provider-notifier-log/README.md): a notifier that writes to the log.

**npm packages**

- [`js/packages`](js/packages/README.md): the core, each provider and the product SDK, one npm package and one
  WASM module each, for a web host to compose.

**Host crates and apps**

- [`@sketch/host-app-web`](apps/host-app-web/README.md): the web host app, composing the npm packages in TypeScript.
- [`host-app-native`](apps/host-app-native/README.md): the native host's crate, linking the core and its providers into
  one library.
- [`host-app-swift`](apps/host-app-swift/README.md): the Swift host app.
- [`host-app-kotlin`](apps/host-app-kotlin/README.md): the Kotlin host app.

**Tools**

- [`tool-uniffi-bindgen`](rust/crates/tool-uniffi-bindgen/README.md): the pinned UniFFI binding generator for Swift
  and Kotlin.

## Run it

Install the prerequisites listed in [docs/development.md](docs/development.md), then:

```sh
make setup
make dev      # the web host app on http://localhost:5181
make swift    # the Swift app
make kotlin   # the Kotlin app
make check    # formatting and lints, then typechecks and tests
```

[`@sketch/host-app-web`](apps/host-app-web/README.md) describes what the web host page lets you choose.

## More

- [docs/departures-from-the-rfc.md](docs/departures-from-the-rfc.md): where the sketch departs from the RFC, and
  what it follows from truapi or leaves out.
- [docs/checklists.md](docs/checklists.md): the files to touch to add one of these:
  - a method;
  - an extension point;
  - a provider;
  - a protocol service.
- [docs/development.md](docs/development.md):
  - prerequisites;
  - the Make targets;
  - why the stop checks need no timer.
