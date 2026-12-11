# @sketch/host-app-web

The web host app. It is a plain TypeScript project. It holds no Rust and no generated code, and imports the core, the
providers and the product SDK as [npm packages](../../js/packages/README.md), the way a project outside this repository
would:

- `@parity/truapi-host`;
- `@parity/truapi-host-provider-wallet-mock`;
- `@parity/truapi-host-provider-notifier-log`;
- `@sketch/product-sdk`.

It implements storage and confirmation on the page, picks the providers, composes them into the core, and drives the
core with a demo product that talks to it through the product SDK.

## Look at

1. [`src/main.ts`](src/main.ts): the runtime built from the page's choices.
2. [`src/tracking-wallet.ts`](src/tracking-wallet.ts): host code around the wallet provider.
3. [`src/ts-wallet.ts`](src/ts-wallet.ts): a wallet written only in TypeScript.
4. [`src/host-extensions.ts`](src/host-extensions.ts): storage and confirmation on the page.
5. [`src/demo-product.ts`](src/demo-product.ts): the demo product, whose product SDK frames go into a product runtime.

## The page

`make dev` serves it on http://localhost:5181. The page lets you pick:

- the wallet, one of:
  - the mock provider wrapped by the tracking wallet;
  - the provider as it is;
  - a TypeScript wallet;
  - none;
- the notifier (the log provider wrapped to show each notice, or none);
- how the user confirmation answers;
- how and when the simulated phone answers sign requests.

The app adds accounts, which the product's subscription sees. The demo product's buttons send one frame each, and the
page lists every frame the core sends back. Reconnecting the product frees its product runtime, which drops its calls in
flight: the core aborts each call's signal, and the tracking wallet marks the request dropped and passes the signal on
to the provider, which cancels its call. A missing wallet or notifier makes the product calls that need it fail as
`Unsupported`.

## Tests

[`src/composition.test.ts`](src/composition.test.ts) checks the compositions through the packages the app imports, each
with its own WASM module, driven by a product through the product SDK's frames:

- a signature through the tracking wallet;
- a declined request;
- a request dropped when the product disconnects;
- the TypeScript wallet;
- the notifier wrapper;
- an account pushed through the tracking wallet and through the TypeScript wallet;
- a stopped subscription that receives no frame;
- storage scoped to each product;
- the providers' own objects passed straight to the core, across the packages' modules.

## Next

- [js/packages](../../js/packages/README.md), the packages it composes.
- [product-sdk](../../rust/crates/product-sdk/README.md), the SDK the page's demo product uses.
