# Checklists

Each step names the files to touch. "Verify" is the command that proves the change on every platform. The UniFFI
export comes from the attributes, and every host's bindings are generated (`make packages`, `make swift`,
`make kotlin`).

## Add a method to an extension point

1. `rust/crates/host-extension/src/<point>.rs`: the method, `async fn(&self, owned values) -> Result<T, <Trait>Error>`,
   any record or enum it names, and any new failure as a `<Trait>Error` variant. It names only this crate's types,
   never the protocol's.
2. `rust/crates/host-runtime/src/services.rs`: the core's call.
3. Every implementation:
   - the providers (`rust/crates/host-provider-*/src/lib.rs`);
   - the web host code (`apps/host-app-web/src/*.ts`);
   - the Swift and Kotlin host code;
   - the test doubles (`rust/crates/host-runtime/src/tests.rs`).

Verify: `make check && make swift && make kotlin`.

## Add an extension point

1. `rust/crates/host-extension/src/<point>.rs`: the trait with `#[extension_point]`, `<Trait>Error` with
   `#[extension_error]`, and its records and enums. For a value the core follows, also a `<Value>Listener` with
   `#[extension_point]`, and `fn set_<value>_listener(&self, listener: Arc<dyn <Value>Listener>)` on the trait.
2. `rust/crates/host-extension/src/lib.rs`: `pub mod <point>;`.
3. `rust/crates/host-runtime/src/lib.rs`: a `HostRuntime` field and a `new` parameter, `Option` if optional. For a
   followed value, also a bus like `src/accounts.rs`'s that implements `<Value>Listener`, handed to
   `set_<value>_listener` in `with_spawner`.
4. `rust/crates/host-runtime/src/services.rs`: the core's calls; an optional one answers `Unsupported` when absent.
5. Every host that builds a `HostRuntime`: the web app and its composition test, the Swift and Kotlin apps, and
   `rust/crates/host-runtime/src/tests.rs`.

Verify: `make check && make swift && make kotlin`.

## Add a provider

1. `rust/crates/host-provider-<name>/src/lib.rs`: a crate depending on `host-extension`, `async-trait` and `uniffi`,
   with `uniffi::setup_scaffolding!()`, the trait's implementation, and an export that hands it to every host: a
   `#[uniffi::export] fn <name>() -> Arc<dyn Trait>` (the notifier's `log_notifier`), or an exported object whose
   method returns one when the provider also needs controls (the wallet's `MockPhone`).
2. `Cargo.toml` at the root: the workspace dependency.
3. Natively, `apps/host-app-native`: its `Cargo.toml` dependency and `use host_provider_<name> as _;`.
4. On the web, its npm package:
   - in the crate, `crate-type = ["lib", "cdylib"]`, the two wasm32 dependencies, and
     `extern crate uniffi_runtime_wasm as _;`, as in the other providers;
   - `js/packages/host-provider-<name>/`: `package.json` named `@sketch/host-provider-<name>`, `tsconfig.json` and
     `src/index.ts`, as in the other providers;
   - its row in `js/packages/README.md`.
5. Host code: pass it to the runtime, or wrap it first.

Verify: `make check && make swift && make kotlin`.

## Add a protocol method or service

For a method:

1. `rust/crates/protocol/src/api/<service>.rs`: its request, response and error types, deriving `Encode` and
   `Decode`, and the method with the next free `#[wire(id = N)]`, taking `&self` and at most one request.
2. `rust/crates/host-runtime/src/services.rs`: its implementation, translating its payloads to and from the extension
   points' types.
3. `rust/crates/product-sdk/src/lib.rs`: its frame builder, and its arm in `describe_frame`.

For a service, also:

1. `rust/crates/protocol/src/api/<service>.rs`: the trait with `#[wire_trait(id = N)]`, the id from truapi's table.
2. `rust/crates/protocol/src/api.rs`: the module, `ProductApi`'s new supertrait, its `methods()` in `methods`, and its
   row in the id table.
3. `rust/crates/host-runtime/src/services.rs`: `impl <Trait> for ProductHost`.

`#[wire_trait]` writes the wire pair constants and the method table.

Verify: `make check`.
