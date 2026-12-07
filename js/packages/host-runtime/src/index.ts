// The core. Importing it loads its WASM module, which sits beside `dist/index.js`.
import { uniffiInitAsync } from "./generated/index";
await uniffiInitAsync(new URL("./host_runtime.wasm", import.meta.url));

// The core, and the extension points with the types they name.
export * from "./generated/host_runtime";
export * from "./generated/host_extension";
