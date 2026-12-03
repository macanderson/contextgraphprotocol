//! Frozen v2 signatures for the ed25519-dalek 3 upgrade (issue #242).
//!
//! These constants come from the published attestation and record vectors at
//! 46cfc690, whose lock uses ed25519-dalek 2.2.0. Keep the witness unchanged
//! across the upgrade: deriving an expected signature with the new library
//! would not prove that an existing signature still verifies.
#![cfg(feature = "attestation")]

use contextgraph_types::attest::{
    AttestationVerdict, ProvenanceAttestation, encode_provenance_link, frame_commitment,
    sign_commitment, verify_commitment,
};
use contextgraph_types::{ContextFrame, FrameKind, Provenance};

const FRAME_COMMITMENT: &str = "cba5cb083177e61ce370ab586dbf7096508e5224ad18d213c902e014796c88ea";
const FRAME_KEY: &str = "ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c";
const FRAME_SIGNATURE: &str = concat!(
    "2f8af919196862e7f946a0117d65522da36592344cf46ffe00ab8e6ec0a6b5cd",
    "b132800b71b5cd161609378d8ebd789a0adc971cdb8856cd195c9154fe2b2d04",
);
// R is the identity point and S is zero. A non-strict verifier can accept this
// for the identity public key, regardless of the signed message.
const WEAK_SIGNATURE: &str = concat!(
    "0100000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000000",
);

fn bytes<const N: usize>(hex: &str) -> [u8; N] {
    assert_eq!(hex.len(), N * 2);
    std::array::from_fn(|i| u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).expect("fixed hex"))
}

fn frame_attestation() -> ProvenanceAttestation {
    ProvenanceAttestation::new(
        format!("sha256:{FRAME_COMMITMENT}"),
        "key-1",
        "ed25519",
        "oxagen",
        FRAME_SIGNATURE,
        "2026-08-27T00:00:00Z",
    )
}

#[test]
fn frozen_v2_frame_signature_verifies_and_signing_stays_byte_identical() {
    let message = bytes::<32>(FRAME_COMMITMENT);
    assert_eq!(
        verify_commitment(&message, &frame_attestation(), &bytes::<32>(FRAME_KEY)),
        AttestationVerdict::Valid
    );
    assert_eq!(
        sign_commitment(
            &message,
            &[7; 32],
            "key-1",
            "oxagen",
            "2026-08-27T00:00:00Z"
        )
        .signature,
        FRAME_SIGNATURE
    );
}

#[test]
fn frozen_v2_frame_preimage_encoding_and_commitment_stay_identical() {
    let mut link = Provenance {
        kind: "file".into(),
        uri: Some("a".into()),
        range: None,
        digest: None,
        method: None,
        by: None,
    };
    assert_eq!(
        encode_provenance_link(&link),
        bytes::<18>("0000000466696c6501000000016100000000")
    );
    link.uri = Some("src/retry.rs".into());
    link.range = Some("L10-L20".into());
    link.digest = Some(format!("sha256:{}", "ab".repeat(32)));
    let mut frame = ContextFrame::full(
        "retry-policy",
        FrameKind::Doc,
        "Retry policy",
        "Retries use exponential backoff.",
        0.87,
        8,
    );
    frame.content_digest = Some(format!("sha256:{}", "cd".repeat(32)));
    frame.provenance = vec![link];
    assert_eq!(
        frame_commitment("repo-graph", &frame),
        bytes::<32>(FRAME_COMMITMENT)
    );
}

#[test]
fn frozen_frame_rejections_keep_strict_verification() {
    let message = bytes::<32>(FRAME_COMMITMENT);
    let key = bytes::<32>(FRAME_KEY);
    let mut altered = frame_attestation();
    altered.signature.replace_range(..2, "00");
    assert_eq!(
        verify_commitment(&message, &altered, &key),
        AttestationVerdict::BadSignature
    );
    let mut noncanonical = frame_attestation();
    noncanonical.signature.replace_range(126.., "ff");
    assert_eq!(
        verify_commitment(&message, &noncanonical, &key),
        AttestationVerdict::BadSignature
    );
    let mut weak = frame_attestation();
    weak.signature = WEAK_SIGNATURE.into();
    let mut identity = [0; 32];
    identity[0] = 1;
    assert_eq!(
        verify_commitment(&message, &weak, &identity),
        AttestationVerdict::BadSignature
    );
}

#[cfg(feature = "record-attestation")]
mod records {
    use super::{WEAK_SIGNATURE, bytes};
    use contextgraph_types::record_attest::{
        record_attestation_message, sign_record_attestation, verify_signed_record_hash,
    };
    use contextgraph_types::{AttestationVerdict, RecordAttestation};

    const HASH: &str = "sha256:b45eebfdfe7e6e5056bf25d84864cf9acd731eef120a1f6de129fb788c3b34dc";
    const KEY: &str = "495b4a0a4a16c5444d8626a7ae0bc6eca613676b51fb947238cb8238baa9fde5";
    const SIGNATURE: &str = concat!(
        "8cce3f453510c50d88821eb57dd1767827ba7ab5e29d072b1fadf29583313a04",
        "635521228a62b3015399ca8676394087a2bb861a4f893ff4912dea43fdccb905",
    );
    const MESSAGE: &str = concat!(
        "636f6e7465787467726170682f6174746573742f312f7265636f7264",
        "b45eebfdfe7e6e5056bf25d84864cf9acd731eef120a1f6de129fb788c3b34dc",
    );

    fn attestation() -> RecordAttestation {
        RecordAttestation::new(
            HASH,
            "record-key",
            "ed25519",
            "oxagen",
            SIGNATURE,
            "2026-08-27T00:00:00Z",
        )
    }

    #[test]
    fn frozen_v2_record_signature_and_preimage_stay_identical() {
        assert_eq!(
            record_attestation_message(HASH).expect("fixed hash"),
            bytes::<60>(MESSAGE)
        );
        assert_eq!(
            verify_signed_record_hash(HASH, &attestation(), &bytes::<32>(KEY)),
            AttestationVerdict::Valid
        );
        let signed = sign_record_attestation(
            HASH,
            b"contextgraph-lifecycle-test-key!",
            "record-key",
            "oxagen",
            "2026-08-27T00:00:00Z",
        )
        .expect("fixed hash");
        assert_eq!(signed.signature, SIGNATURE);
    }

    #[test]
    fn frozen_record_rejections_keep_strict_verification() {
        let mut altered = attestation();
        altered.signature.replace_range(..2, "00");
        assert_eq!(
            verify_signed_record_hash(HASH, &altered, &bytes::<32>(KEY)),
            AttestationVerdict::BadSignature
        );
        let mut noncanonical = attestation();
        noncanonical.signature.replace_range(126.., "ff");
        assert_eq!(
            verify_signed_record_hash(HASH, &noncanonical, &bytes::<32>(KEY)),
            AttestationVerdict::BadSignature
        );
        let mut weak = attestation();
        weak.signature = WEAK_SIGNATURE.into();
        let mut identity = [0; 32];
        identity[0] = 1;
        assert_eq!(
            verify_signed_record_hash(HASH, &weak, &identity),
            AttestationVerdict::BadSignature
        );
    }
}
