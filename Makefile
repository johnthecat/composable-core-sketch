# Run `make help` for the targets.

.DEFAULT_GOAL := help
.PHONY: help setup packages build dev preview fmt fmt-check clippy typecheck test check swift kotlin native clean

# The dated nightly for rustfmt, from nightly-toolchain unless set.
NIGHTLY_TOOLCHAIN ?= $(shell head -n1 nightly-toolchain)
# A bun on PATH, otherwise the one the root devDependencies install.
BUN ?= $(shell command -v bun 2>/dev/null || echo $(CURDIR)/node_modules/.bin/bun)
BIN := $(CURDIR)/node_modules/.bin
HOST_APP := apps/host-app-web
# One npm package per crate the web host imports, each with its own WASM
# module; see `js/packages/README.md`.
PACKAGES := $(patsubst %/package.json,%,$(wildcard js/packages/*/package.json))
PRETTIER_FILES := "apps/*/src/**/*.ts" "apps/*/*.ts" "js/packages/*/src/**/*.ts" "!**/generated/**"
# The wasm-bindgen the lock resolves. uniffi-bindgen-react-native runs its CLI,
# at exactly this version, over each WASM binary: the crates reach wasm-bindgen
# for the browser's microtasks, timers and console.
WASM_BINDGEN_VERSION := $(shell awk '/^name = "wasm-bindgen"$$/ { getline; gsub(/"/, "", $$3); print $$3 }' Cargo.lock)

help: ## Show this help.
	@awk 'BEGIN { FS = ":.*##"; printf "Usage: make <target>\n\nTargets:\n" } \
	      /^[a-zA-Z0-9_-]+:.*?##/ { printf "  %-12s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

setup: ## Install the JS dependencies, the pinned nightly, the wasm32 target and wasm-bindgen's CLI.
	npm install
	rustup toolchain install "$(NIGHTLY_TOOLCHAIN)" --component rustfmt
	rustup target add wasm32-unknown-unknown
	cargo install wasm-bindgen-cli --version "$(WASM_BINDGEN_VERSION)" --locked

packages: ## Build each crate's npm package: its WASM binary, TypeScript bindings and `dist/`.
	for package in $(PACKAGES); do node scripts/build-package.mjs $$package || exit 1; done

build: packages ## Build the web host app for production.
	cd $(HOST_APP) && $(BIN)/tsc -p tsconfig.json && $(BIN)/vite build

dev: packages ## Serve the web host app on http://localhost:5181 with Vite.
	cd $(HOST_APP) && $(BIN)/vite

preview: build ## Serve the web host app's production build on the same port.
	cd $(HOST_APP) && $(BIN)/vite preview

fmt: ## Format Rust (pinned nightly) and TypeScript.
	cargo +$(NIGHTLY_TOOLCHAIN) fmt --all
	$(BIN)/prettier --write $(PRETTIER_FILES)

fmt-check: ## Check formatting without changing files.
	cargo +$(NIGHTLY_TOOLCHAIN) fmt --all -- --check
	$(BIN)/prettier --check $(PRETTIER_FILES)

# The wasm32 pass lints what only the web build compiles, such as the core's
# spawner and the providers' browser timer and console: the crate each
# package's `package.json` names.
WASM_CRATES := $(foreach package,$(PACKAGES),-p $(shell node -p "require('./$(package)/package.json').crate"))

clippy: ## Clippy, warnings denied: the native workspace, then the crates the packages build for wasm32.
	CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets
	CARGO_BUILD_WARNINGS=deny cargo clippy $(WASM_CRATES) --target wasm32-unknown-unknown

typecheck: packages ## Typecheck the web host app, tests included.
	cd $(HOST_APP) && $(BIN)/tsc -p tsconfig.test.json

test: packages ## Rust tests, then the web host app's composition tests under bun.
	cargo test --workspace
	cd $(HOST_APP) && $(BUN) test

check: fmt-check clippy typecheck test ## Everything CI would run.

swift: ## Build the host library and generate Swift bindings. Then run the Swift app.
	./scripts/native-bindings.sh swift
	cd apps/host-app-swift && swift run HostAppSwift

kotlin: ## Build the host library and generate Kotlin bindings. Then run the Kotlin app.
	./scripts/native-bindings.sh kotlin
	cd apps/host-app-kotlin && ./gradlew --console=plain -q run

native: swift kotlin ## Run both native apps.

clean: ## Remove build and generated outputs.
	cargo clean
	rm -rf js/packages/*/src/generated js/packages/*/dist apps/*/dist
	rm -rf apps/host-app-swift/.build apps/host-app-swift/Sources/HostAppNative apps/host-app-swift/Sources/HostAppNativeFFI
	rm -rf apps/host-app-kotlin/build apps/host-app-kotlin/.gradle apps/host-app-kotlin/.kotlin
	find . -name '*.tsbuildinfo' -not -path './node_modules/*' -delete
