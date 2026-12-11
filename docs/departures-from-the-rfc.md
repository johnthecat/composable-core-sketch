# Where the sketch departs from the RFC

1. **Everything the host supplies is an extension point the core defines in `truapi`.** Replaces the RFC's
   `HostCallbacks`: storage and confirmation are extension points like the wallet and the notifier, required by
   `HostRuntime::new` while the other two are `Option`. The product's `ProductContext` and `FrameSink` are a UniFFI
   record and a foreign trait there too, so every host gets their bindings like the rest. Each extension point is a
   public module of `truapi`, such as `truapi::wallet`, holding:
   - its trait;
   - its error;
   - the types it names.
2. **The crates compose two ways: in one native library, or as npm packages.** Each crate exports its own API through
   UniFFI. The two ways:
   - A native host has its own crate, `apps/host-app-native`, which links the core, the providers it picks and the
     product SDK for its demo product into one library. A real host links its own set, and no product SDK.
   - On the web the sketch keeps the RFC's separate provider WASM binaries. The core, each provider and the product SDK
     are each an npm package with its own WASM module (see [js/packages](../js/packages/README.md)), and a web host
     composes them in TypeScript with no Rust toolchain.

   The trade-off is size: each module links UniFFI and the shared crates again. The four modules come to about 690 KB,
   while one binary holding all four crates is about 310 KB. `truapi`'s UniFFI exports sit behind its opt-in `uniffi`
   feature, which the product SDK leaves off, so the product SDK's module carries none of them.

3. **UniFFI for every host, not a second binding layer for the web.** Replaces `truapi-codegen` writing `src/wasm.rs`
   and a hand-written TypeScript package: every export is a UniFFI export, and
   [uniffi-bindgen-react-native](https://github.com/jhugman/uniffi-bindgen-react-native)'s `wasm2` flavour generates
   each npm package's TypeScript from its crate's WASM binary, as `uniffi-bindgen` generates Swift and Kotlin from the
   native library. A web host implements an extension point as a plain TypeScript object and gets a provider as a UniFFI
   object, with nothing written per platform.

   An extension point uses UniFFI's own attributes, `#[uniffi::export(with_foreign)]` on its trait and
   `derive(uniffi::Error)` on its error, with no macro of its own. `#[wire_trait]`, from `truapi-macros`, writes the
   protocol's method tables.

   The costs:
   - the workspace stays on the UniFFI version uniffi-bindgen-react-native supports, 0.31 for now;
   - the CLI of the `wasm-bindgen` the lock resolves must be installed, because the core still reaches the browser's
     microtasks, timers and console through it;
   - [`scripts/build-package.mjs`](../scripts/build-package.mjs) fixes the generated TypeScript in two places, so that
     objects pass between the packages' modules and a foreign object passes inside an `Option`.

4. **`HostRuntime`'s constructor, not `createHostRuntime`.** Replaces `@parity/truapi-host/js`'s `createHostRuntime`:
   `HostRuntime::new` is a UniFFI constructor with one parameter per extension point, which Swift, Kotlin and TypeScript
   (`new HostRuntime(...)`) call alike. TypeScript's own type checker holds each object a web host passes to the
   generated interface.
5. **Calls go from the core to an extension point; changes are pushed into the core.** A call is
   `async fn(&self, owned values) -> Result<T, E>`. No call stays pending to deliver changes (see
   [pushed changes](../rust/crates/truapi/README.md#pushed-changes)).
6. **Dropping a call follows truapi's rule.** A product runtime owns its calls in flight, so freeing it drops them. The
   core dropping a call cancels a Swift or Kotlin implementation's task, and aborts the `AbortSignal` a TypeScript
   implementation is handed. A Rust provider behind a foreign wrapper is cancelled from Kotlin, and from TypeScript when
   the wrapper passes its signal on. Behind a Swift wrapper it finishes its call, because UniFFI's Swift bindings do not
   drop a Rust future when the task awaiting it is cancelled
   ([uniffi-rs#3007](https://github.com/mozilla/uniffi-rs/pull/3007)), and the core discards the result; so does a
   TypeScript implementation that ignores its signal.
7. **Errors and their names.** An extension point fails with the protocol error of the method it serves, which the core
   passes to the product unchanged. It declares `<Trait>Error` only where the protocol has no error enum to reuse: the
   user confirmation, which no method serves, and the wallet's account list, whose protocol error is a bare reason.
   Either error lists the declared failures and `Unknown { reason }`, and implements
   `From<uniffi::UnexpectedUniFFICallbackError>`, so anything a foreign implementation throws that is not the declared
   error becomes `Unknown`. TypeScript throws and catches a declared error as UniFFI's generated error class, such as
   `HostSignRawError.Rejected`, tested with `HostSignRawError.instanceOf`; Kotlin keeps UniFFI's `<Name>Exception`. An
   extension point and every type it names live in `truapi`, because UniFFI's Kotlin bindings do not compile a foreign
   trait's async method whose error or return type comes from another crate
   ([uniffi-rs#2675](https://github.com/mozilla/uniffi-rs/issues/2675)).
8. **One UniFFI namespace per crate.** Library mode generates bindings per crate from one library or WASM binary:
   - Swift compiles them into one module, `HostAppNative`;
   - Kotlin gets a package per crate;
   - each npm package exports its own crate's module.
9. **Extension points name protocol types.** The extension points sit in `truapi` beside the protocol, and name its
   types where they carry protocol data, such as the wallet's `ProductAccount` and `HostSignRawRequest`, so the core
   passes them through. They build without the core, which is behind `truapi`'s `runtime` feature, so a provider depends
   on `truapi` without linking the core.

## What follows truapi, and what is left out

Followed:

- the protocol traits with wire ids;
- the frame layout and leg bytes;
- per-method tables that each frame is routed through;
- one host object per product serving each service (`ProductHost`);
- `productRuntime(product, { emitFrame })` and `receiveFrame`;
- the trait ids, listed in [`api.rs`](../rust/crates/truapi/src/api.rs);
- generated files ignored by git.

Left out, since none changes how an extension point attaches:

- the real product side: the RFC leaves the protocol as it is, so each host plays a demo product over a small
  [product-sdk](../rust/crates/product-sdk/README.md) of its own. The real
  [product-sdk](https://github.com/paritytech/product-sdk) wraps truapi's generated TypeScript client, `@parity/truapi`,
  which this sketch leaves out with its iframe handshake;
- protocol versioning: truapi carries each payload in a versioned envelope and serves it through
  `version(request).exec(...)`. Here each method names its request, response and error types directly, so a frame's
  payload is that type's SCALE encoding, and a method without a request sends an empty payload;
- the protocol error truapi answers on its reserved address for a frame no method serves; the sketch drops such a frame;
- the `<Bytes>…</Bytes>` wrapping truapi's signing host puts around a raw message; the wallet signs the payload as the
  product sent it;
- the `Cancel` leg;
- host-initiated subscriptions;
- the handshake;
- request timeouts;
- the wire schema hash;
- the debug tap;
- running the core in a Web Worker.

The mock and TypeScript wallets' keys and signatures are SHA-2 hashes standing in for real ones.
