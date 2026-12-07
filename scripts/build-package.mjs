#!/usr/bin/env node
// Builds one crate's npm package, given the package's directory:
//
//   node scripts/build-package.mjs js/packages/host-runtime
//
// The package `@sketch/<crate>` is built from the workspace crate `<crate>`.
//
// 1. `ubrn build wasm2` builds the crate for wasm32. It writes the crate's
//    TypeScript bindings into `src/generated/`, along with those of every
//    crate it links, and stages the binary beside them.
// 2. Two fixes to those bindings, below. Each package carries its own copy of
//    the shared crates' bindings, and objects pass between packages.
// 3. `bun build` bundles `src/index.ts` into `dist/index.js` and copies the
//    binary next to it. `tsc` writes the declarations. `dist/` is the package.
//
// The binding fixes work around uniffi-bindgen-react-native 0.31.0-8. Drop
// each one once ubrn does the same.
//
// - Which module owns an object: a bindings file decides an object is
//   Rust-backed when it carries the type's name under a global symbol. A
//   `Wallet` built by the wallet package's module carries the same name as
//   one built by the core's. The core's module would then take the wallet's
//   pointer as its own. This rewrites the check to `instanceof` the file's
//   own class, so each module treats another module's objects as foreign:
//   ones written in TypeScript, which it calls through their methods.
// - A foreign object in an `Option`: `@ubjs/core` registers a foreign object
//   only when the object is a call's own argument (`lower`). Inside an
//   `Option`, a sequence or a record, it writes the object with
//   `writeIntoCursor`. That accepts only the module's own objects and throws
//   "Cannot lower this object to a pointer". `HostRuntime`'s constructor
//   takes its wallet and notifier as `Option`s. This gives each converter for
//   a trait that foreign code implements a `writeIntoCursor` that goes
//   through `lower`.
//
// The wasm-bindgen CLI at the lock's version must be on PATH, or named by
// `UBRN_WASM_BINDGEN`; `make setup` installs it.

import { execFileSync } from "node:child_process";
import {
  copyFileSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from "node:fs";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const bin = (name) => join(root, "node_modules/.bin", name);
const dir = resolve(process.argv[2] ?? ".");
const generated = join(dir, "src/generated");
const dist = join(dir, "dist");

const run = (command, args) =>
  execFileSync(command, args, { cwd: dir, stdio: "inherit" });

// The crate the package is named after, and the config `ubrn` reads.
const { name } = JSON.parse(readFileSync(join(dir, "package.json"), "utf8"));
const crate = name.replace(/^@sketch\//, "");
const metadata = JSON.parse(
  execFileSync("cargo", ["metadata", "--no-deps", "--format-version", "1"], {
    cwd: root,
    maxBuffer: 64 * 1024 * 1024,
  }),
);
const manifest = metadata.packages.find(
  (cargoPackage) => cargoPackage.name === crate,
)?.manifest_path;
if (manifest === undefined) {
  throw new Error(`${name}: no workspace crate named ${crate}`);
}
const config = join(root, "target/ubrn", `${crate}.yaml`);
mkdirSync(dirname(config), { recursive: true });
writeFileSync(
  config,
  `rust:\n  directory: ${root}\n  manifestPath: ${manifest}\nwasm2:\n  ts: ${generated}\n`,
);

rmSync(generated, { recursive: true, force: true });
rmSync(dist, { recursive: true, force: true });
run(bin("ubrn"), ["build", "wasm2", "--config", config, "--release"]);

writeFileSync(
  join(generated, "foreign-object-converter.ts"),
  `// Written by scripts/build-package.mjs, which says why.
import {
  FfiConverterObjectWithCallbacks,
  FfiConverterUInt64,
  type RustBufferAllocator,
} from "@ubjs/core";
import type { Cursor } from "@ubjs/core";

export class FfiConverterForeignObject<T> extends FfiConverterObjectWithCallbacks<T> {
  writeIntoCursor(value: T, cursor: Cursor): void {
    // Neither branch of \`lower\` allocates: it returns a handle.
    const noAllocator = undefined as unknown as RustBufferAllocator;
    FfiConverterUInt64.writeIntoCursor(this.lower(value, noAllocator), cursor);
  }
}
`,
);

for (const file of readdirSync(generated)) {
  if (
    !file.endsWith(".ts") ||
    file.endsWith("-ffi.ts") ||
    file.endsWith(".d.ts")
  ) {
    continue;
  }
  const path = join(generated, file);
  let text = readFileSync(path, "utf8");
  const factories = text.match(/isConcreteType\(obj_: any\)/g)?.length ?? 0;
  let owned = 0;
  text = text.replace(
    /obj_\[uniffiTypeNameSymbol\] === "(\w+)"/g,
    (_, name) => {
      owned += 1;
      return `obj_ instanceof ${name}`;
    },
  );
  if (owned !== factories) {
    throw new Error(
      `${file}: rewrote ${owned} of ${factories} isConcreteType checks`,
    );
  }
  const foreign = text.split("new FfiConverterObjectWithCallbacks(").length - 1;
  if (foreign > 0) {
    text = text.replaceAll(
      "new FfiConverterObjectWithCallbacks(",
      "new FfiConverterForeignObject(",
    );
    // Imports are hoisted, and `// @ts-nocheck` must stay first.
    text += `\nimport { FfiConverterForeignObject } from "./foreign-object-converter";\n`;
  }
  writeFileSync(path, text);
}
const [wasm, ...others] = readdirSync(generated).filter(
  (file) => file.endsWith(".wasm") && !file.endsWith("_bg.wasm"),
);
if (wasm === undefined || others.length > 0) {
  throw new Error(`expected one staged binary in ${generated}`);
}
run(bin("bun"), [
  "build",
  "src/index.ts",
  "--outdir",
  "dist",
  "--format",
  "esm",
  "--target",
  "browser",
  "--external",
  "@ubjs/*",
]);
copyFileSync(join(generated, wasm), join(dist, wasm));
run(bin("tsc"), ["-p", "tsconfig.json"]);
process.stdout.write(`${basename(dir)}: dist/index.js, dist/${wasm}\n`);
