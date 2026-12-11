//! The fixed-length byte values the protocol and the extension points carry.
//! UniFFI hands each to a host as bytes: `Data` in Swift, `ByteArray` in
//! Kotlin, `Uint8Array` in TypeScript, and rejects one of the wrong length. A
//! byte string of any length is a plain `Vec<u8>`.

/// A 32-byte value, such as a public key.
pub type Bytes32 = [u8; 32];

/// A 64-byte value, such as a signature.
pub type Bytes64 = [u8; 64];

#[cfg(feature = "uniffi")]
uniffi::custom_type!(Bytes32, Vec<u8>, {
	remote,
	lower: |bytes| bytes.to_vec(),
	try_lift: |bytes| Ok(bytes.as_slice().try_into()?),
});

#[cfg(feature = "uniffi")]
uniffi::custom_type!(Bytes64, Vec<u8>, {
	remote,
	lower: |bytes| bytes.to_vec(),
	try_lift: |bytes| Ok(bytes.as_slice().try_into()?),
});
