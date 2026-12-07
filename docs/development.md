# Development

## Prerequisites

- Rust 1.98 or newer, the workspace's `rust-version`, with the `wasm32-unknown-unknown` target;
- the dated nightly in `nightly-toolchain` with rustfmt;
- `wasm-bindgen-cli` at the version `Cargo.lock` resolves for `wasm-bindgen` (`make setup` installs it), on `PATH`
  or named by `UBRN_WASM_BINDGEN`;
- Node 20.19 or newer, as Vite 8 requires;
- bun, on `PATH` or from the root `devDependencies`.

For the native apps: Xcode's command line tools (Swift 5.9 or newer), and a JDK 21 or newer on `PATH` or in
`JAVA_HOME`; the Kotlin app's Gradle wrapper fetches Gradle itself. Make is the only command layer; the npm packages
declare no scripts, and `make packages` builds them. `NIGHTLY_TOOLCHAIN` overrides the nightly in `nightly-toolchain`.

uniffi-bindgen-react-native comes from the root `devDependencies` as `ubrn`. Its first run builds the command with
cargo, which takes a minute.

## Pipeline

| Target           | What it does                                                                                                                         |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------ |
| `make help`      | lists the targets                                                                                                                    |
| `make setup`     | `npm install`, the pinned nightly with rustfmt, the wasm32 target, `wasm-bindgen-cli` at the locked version                          |
| `make packages`  | `scripts/build-package.mjs` for each of `js/packages/*`: the crate for wasm32 through `ubrn build wasm2`, its bindings, then `dist/` |
| `make build`     | `packages`, then typecheck and `vite build` for `apps/host-app-web`                                                                  |
| `make dev`       | `packages`, then Vite for the host app on :5181                                                                                      |
| `make preview`   | `build`, then the production build on the same port                                                                                  |
| `make fmt`       | `cargo +<nightly> fmt --all` and prettier; `make fmt-check` checks only                                                              |
| `make clippy`    | clippy with warnings denied (`CARGO_BUILD_WARNINGS=deny`) on the native workspace, then on wasm32 for each package's crate           |
| `make typecheck` | `packages`, then `tsc` over the app, tests included                                                                                  |
| `make test`      | `packages`, then `cargo test --workspace` and `bun test` in `apps/host-app-web`                                                      |
| `make check`     | `fmt-check`, `clippy`, `typecheck`, `test`                                                                                           |
| `make swift`     | `scripts/native-bindings.sh swift` (builds `host-app-native`, generates bindings), `swift run HostAppSwift`                          |
| `make kotlin`    | `scripts/native-bindings.sh kotlin`, `./gradlew run`                                                                                 |
| `make native`    | both native apps                                                                                                                     |
| `make clean`     | removes build and generated outputs                                                                                                  |

No bindings are committed: every host's are generated from UniFFI's metadata, each npm package's from its crate's WASM
binary and the native hosts' from their library.

## Tests

Each package README says what its tests prove. The stop checks run in the web host app's composition test and in
both native apps.

The stop checks wait on no timer. The host serves a product's frames in order, so the answer to a call made after
the stop proves the stop was served (natively, `receive_frame` serves it before it returns). An item for a later push
would then reach the product before the answer to a call made after that push, because the core runs calls in the
order they are woken. So each check fails when stopping is broken, and passes only because no item can be sent.
