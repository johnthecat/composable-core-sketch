//! The fixed-length byte values extension points carry. UniFFI hands each to a
//! host as bytes: `Data` in Swift, `ByteArray` in Kotlin, `Uint8Array` in
//! TypeScript, and rejects one of the wrong length. A byte string of any length
//! is a plain `Vec<u8>`.

/// A 32-byte value, such as a public key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bytes32(pub [u8; 32]);

/// A 64-byte value, such as a signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bytes64(pub [u8; 64]);

uniffi::custom_type!(Bytes32, Vec<u8>, {
	lower: |bytes| bytes.0.to_vec(),
	try_lift: |bytes| Ok(Bytes32(bytes.as_slice().try_into()?)),
});

uniffi::custom_type!(Bytes64, Vec<u8>, {
	lower: |bytes| bytes.0.to_vec(),
	try_lift: |bytes| Ok(Bytes64(bytes.as_slice().try_into()?)),
});
