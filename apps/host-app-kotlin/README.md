# host-app-kotlin

A Kotlin host app on the JVM. It loads the library of [host-app-native](../host-app-native/README.md) and plays a
demo product that uses [product-sdk](../../rust/crates/product-sdk/README.md). `make kotlin` builds and runs it.

## Look at

1. [`src/main/kotlin/Main.kt`](src/main/kotlin/Main.kt): the web host app's composition in Kotlin, driven by the demo
   product.
2. [`build.gradle.kts`](build.gradle.kts): how the app loads the library through JNA.

## Tests

The app checks the same two things as [the Swift app](../host-app-swift/README.md#tests) as it runs.
