# Where the sketch departs from the RFC

1. **Everything the host supplies is an extension point the core defines in its interface crate, `host-extension`.**
   Replaces the RFC's `HostCallbacks`: storage and
   confirmation are extension points like the wallet and the notifier, required by `HostRuntime::new` while the other
   two are `Option`. The product's `ProductContext` and `FrameSink` are a UniFFI record and an `#[extension_point]`
   there too, so every host gets their bindings like the rest. Each extension point is a public module of the
   interface crate, such as `host_extension::wallet`, holding:
   - its trait;
   - its error;
   - the types it names.
2. **The crates compose two ways: in one native library, or as npm packages.** Replaces the interface crate's
   `export` Cargo feature: each crate exports its own API through UniFFI. The two ways:
   - A native host has its own crate, `apps/host-app-native`, which links the core, the providers it picks and the
     product SDK for its demo product into one library. A real host links its own set, and no product SDK.
   - On the web the sketch keeps the RFC's separate provider WASM binaries. The core, each provider and the product
     SDK are each an npm package with its own WASM module (see [js/packages](../js/packages/README.md)), and a web
     host composes them in TypeScript with no Rust toolchain.

   The trade-off is size: each module links UniFFI and the shared crates again. The four modules come to about
   730 KB, while one binary holding all four crates is about 310 KB.

3. **UniFFI for every host, not a second binding layer for the web.** Replaces `truapi-codegen` writing `src/wasm.rs`
   and a hand-written TypeScript package: every export is a UniFFI export, and
   [uniffi-bindgen-react-native](https://github.com/jhugman/uniffi-bindgen-react-native)'s `wasm2` flavour generates
   each npm package's TypeScript from its crate's WASM binary, as `uniffi-bindgen` generates Swift and Kotlin from
   the native library. A web host implements an extension point as a plain TypeScript object and gets a provider as a
   UniFFI object, with nothing written per platform.

   `#[extension_point]` adds the UniFFI export to a trait, `#[extension_error]` adds the catch-all variant to its
   error, and `#[wire_trait]` writes the protocol's method tables. Each layer's macros sit in a crate beside it,
   `host-extension-macros` and `protocol-macros`, as truapi's protocol macros sit in `truapi-macros`.

   The costs:
   - the workspace stays on the UniFFI version uniffi-bindgen-react-native supports, 0.31 for now;
   - the CLI of the `wasm-bindgen` the lock resolves must be installed, because the core still reaches the browser's
     microtasks, timers and console through it;
   - [`scripts/build-package.mjs`](../scripts/build-package.mjs) fixes the generated TypeScript in two places, so
     that objects pass between the packages' modules and a foreign object passes inside an `Option`.

4. **`HostRuntime`'s constructor, not `createHostRuntime`.** Replaces `@parity/truapi-host/js`'s
   `createHostRuntime`: `HostRuntime::new` is a UniFFI constructor with one parameter per extension point, which
   Swift, Kotlin and TypeScript (`new HostRuntime(...)`) call alike. TypeScript's own type checker holds each object a
   web host passes to the generated interface.
5. **Calls go from the core to an extension point; changes are pushed into the core.** A call is
   `async fn(&self, owned values) -> Result<T, <Trait>Error>`. No call stays pending to deliver changes (see
   [pushed changes](../rust/crates/host-extension/README.md#pushed-changes)).
6. **Dropping a call follows truapi's rule.** A product runtime owns its calls in flight, so freeing it drops them.
   The core dropping a call cancels a Swift or Kotlin implementation's task, and aborts the `AbortSignal` a
   TypeScript implementation is handed. A Rust provider behind a foreign wrapper finishes its call, and the core
   discards the result; so does a TypeScript implementation that ignores its signal.
7. **Errors and their names.** `<Trait>Error` lists only declared failures. `#[extension_error]` adds
   `Unknown { reason }`, `From<String>` and `From<UnexpectedUniFFICallbackError>`, so anything a foreign
   implementation throws that is not the declared error becomes `Unknown`. TypeScript throws and
   catches a declared error as UniFFI's generated error class, such as `WalletError.Rejected`, tested with
   `WalletError.instanceOf`; Kotlin keeps UniFFI's `<Trait>Exception`. An error is a type of its trait's crate,
   because UniFFI's Kotlin bindings cannot lower another crate's error from a foreign trait's async method.
8. **One UniFFI namespace per crate.** Library mode generates bindings per crate from one library or WASM binary:
   - Swift compiles them into one module, `HostAppNative`;
   - Kotlin gets a package per crate;
   - each npm package exports its own crate's module. `@sketch/host-runtime` also exports the interface crate's
     module.
9. **The protocol stays behind the core.** Only a product and the core depend on the protocol. The extension points
   carry their own types, such as the wallet's `WalletAccount` and `Bytes32`, and the core translates between
   them and the protocol's payloads in `host-runtime/src/services.rs`. So a provider never sees the protocol, and the
   protocol has no UniFFI export: no host gets bindings for it.

## What follows truapi, and what is left out

Followed:

- the protocol traits with wire ids;
- the frame layout and leg bytes;
- per-method tables that each frame is routed through;
- one host object per product serving each service (`ProductHost`);
- `productRuntime(product, { emitFrame })` and `receiveFrame`;
- the trait ids, listed in [`api.rs`](../rust/crates/protocol/src/api.rs);
- generated files ignored by git.

Left out, since none changes how an extension point attaches:

- the real product side: the RFC leaves the protocol as it is, so each host plays a demo product over a small
  [product-sdk](../rust/crates/product-sdk/README.md) of its own. The real
  [product-sdk](https://github.com/paritytech/product-sdk) wraps truapi's generated TypeScript client,
  `@parity/truapi`, which this sketch leaves out with its iframe handshake;
- protocol versioning: truapi carries each payload in a versioned envelope and serves it through
  `version(request).exec(...)`. Here each method names its request, response and error types directly, so a frame's
  payload is that type's SCALE encoding, and a method without a request sends an empty payload;
- the protocol error truapi answers on its reserved address for a frame no method serves; the sketch drops such a
  frame;
- the `<Bytes>…</Bytes>` wrapping truapi's signing host puts around a raw message; the wallet signs the payload as
  the product sent it;
- the `Cancel` leg;
- host-initiated subscriptions;
- the handshake;
- request timeouts;
- the wire schema hash;
- the debug tap;
- running the core in a Web Worker.

The mock and TypeScript wallets' keys and signatures are SHA-2 hashes standing in for real ones.
