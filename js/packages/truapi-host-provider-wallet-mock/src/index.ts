// The wallet provider. Importing it loads its WASM module, which sits beside
// `dist/index.js`.
import { uniffiInitAsync } from "./generated/index";
await uniffiInitAsync(
  new URL("./truapi_host_provider_wallet_mock.wasm", import.meta.url),
);

export * from "./generated/truapi_host_provider_wallet_mock";
