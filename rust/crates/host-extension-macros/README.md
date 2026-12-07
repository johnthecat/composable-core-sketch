# host-extension-macros

The two attributes the interface crate, `host-extension`, declares its extension points with. A proc macro needs a
crate of its own; nothing but `host-extension` uses these.

## Look at

1. [`src/lib.rs`](src/lib.rs): `#[extension_point]`, which adds the UniFFI export every host's bindings come from.
2. [`src/extension_error.rs`](src/extension_error.rs): the `Unknown` variant every extension point error gets, and the
   conversions into it.

## Next

- [host-extension](../host-extension/README.md), the crate these attributes serve.
