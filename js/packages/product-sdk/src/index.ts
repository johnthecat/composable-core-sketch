// The product SDK. Importing it loads its WASM module, which sits beside
// `dist/index.js`.
import { uniffiInitAsync } from "./generated/index";
await uniffiInitAsync(new URL("./product_sdk.wasm", import.meta.url));

export * from "./generated/product_sdk";
