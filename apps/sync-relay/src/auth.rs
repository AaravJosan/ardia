use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_CLOCK_SKEW_MS: i64 = 5 * 60 * 1000;
pub const ENTITLEMENT_DOMAIN: &[u8] = b"ardia-sync-entitlement/v1\n";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntitlementClaims {
    pub v: u8,
    pub tier: String,
    pub exp_ms: i64,
    #[serde(default)]
    pub quota_bytes: Option<u64>,
    #[serde(default)]
    pub max_devices: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntitlementError {
    Missing,
    Invalid,
    Expired,
}

pub fn sign_entitlement_token(signing_key: &SigningKey, claims: &EntitlementClaims) -> String {
    let payload = serde_json::to_vec(claims).expect("serializable entitlement claims");
    let payload_b64 = URL_SAFE_NO_PAD.encode(&payload);
    let mut signed = Vec::with_capacity(ENTITLEMENT_DOMAIN.len() + payload_b64.len());
    signed.extend_from_slice(ENTITLEMENT_DOMAIN);
    signed.extend_from_slice(payload_b64.as_bytes());
    let sig = signing_key.sign(&signed);
    format!("{payload_b64}.{}", URL_SAFE_NO_PAD.encode(sig.to_bytes()))
}

pub fn verify_entitlement_token(
    issuer_key: &VerifyingKey,
    token: &str,
    server_now_ms: i64,
    grace_ms: i64,
) -> Result<EntitlementClaims, EntitlementError> {
    let Some((payload_b64, sig_b64)) = token.split_once('.') else {
        return Err(EntitlementError::Invalid);
    };
    if payload_b64.is_empty() || sig_b64.is_empty() || payload_b64.len() > 2048 {
        return Err(EntitlementError::Invalid);
    }
    let Ok(sig_bytes) = URL_SAFE_NO_PAD.decode(sig_b64) else {
        return Err(EntitlementError::Invalid);
    };
    let Ok(sig_arr): Result<[u8; 64], _> = sig_bytes.try_into() else {
        return Err(EntitlementError::Invalid);
    };
    let sig = Signature::from_bytes(&sig_arr);
    let mut signed = Vec::with_capacity(ENTITLEMENT_DOMAIN.len() + payload_b64.len());
    signed.extend_from_slice(ENTITLEMENT_DOMAIN);
    signed.extend_from_slice(payload_b64.as_bytes());
    if issuer_key.verify(&signed, &sig).is_err() {
        return Err(EntitlementError::Invalid);
    }
    let Ok(payload_raw) = URL_SAFE_NO_PAD.decode(payload_b64) else {
        return Err(EntitlementError::Invalid);
    };
    let Ok(claims) = serde_json::from_slice::<EntitlementClaims>(&payload_raw) else {
        return Err(EntitlementError::Invalid);
    };
    if claims.v != 1 || claims.tier.is_empty() || claims.tier.len() > 32 {
        return Err(EntitlementError::Invalid);
    }
    let deadline = claims.exp_ms.saturating_add(grace_ms.max(0));
    if server_now_ms > deadline {
        return Err(EntitlementError::Expired);
    }
    Ok(claims)
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub fn is_tag(value: &str) -> bool {
    (16..=64).contains(&value.len())
        && value
            .bytes()
            .all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7' | b'0'..=b'9' | b'-' | b'_'))
}

pub fn is_device_id(value: &str) -> bool {
    (1..=128).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

pub fn decode_verifying_key(pub_b64: &str) -> Option<VerifyingKey> {
    let raw = URL_SAFE_NO_PAD.decode(pub_b64).ok()?;
    let bytes: [u8; 32] = raw.try_into().ok()?;
    VerifyingKey::from_bytes(&bytes).ok()
}

pub fn canonical_signing_input(
    method: &str,
    path: &str,
    timestamp_ms: i64,
    body_sha256_hex: &str,
) -> String {
    format!("{method}\n{path}\n{timestamp_ms}\n{body_sha256_hex}")
}

pub fn verify_request_with_key(
    key: &VerifyingKey,
    method: &str,
    path: &str,
    timestamp_ms: i64,
    body_sha256_hex: &str,
    sig_b64: &str,
    server_now_ms: i64,
) -> bool {
    if (server_now_ms - timestamp_ms).abs() > MAX_CLOCK_SKEW_MS {
        return false;
    }
    let Ok(sig_bytes) = URL_SAFE_NO_PAD.decode(sig_b64) else {
        return false;
    };
    let Ok(sig_arr): Result<[u8; 64], _> = sig_bytes.try_into() else {
        return false;
    };
    let sig = Signature::from_bytes(&sig_arr);
    let msg = canonical_signing_input(method, path, timestamp_ms, body_sha256_hex);
    key.verify(msg.as_bytes(), &sig).is_ok()
}

pub fn verify_request_signature(
    pub_b64: &str,
    method: &str,
    path: &str,
    timestamp_ms: i64,
    body_sha256_hex: &str,
    sig_b64: &str,
    server_now_ms: i64,
) -> bool {
    let Some(key) = decode_verifying_key(pub_b64) else {
        return false;
    };
    verify_request_with_key(
        &key,
        method,
        path,
        timestamp_ms,
        body_sha256_hex,
        sig_b64,
        server_now_ms,
    )
}

pub fn hash_pairing_code(code: &str) -> String {
    let normalized: String = code
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_uppercase())
        .collect();
    sha256_hex(format!("ardia-pair-v1:{normalized}").as_bytes())
}

pub fn generate_pairing_code() -> String {
    use rand::RngCore as _;
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rng = rand::rngs::OsRng;
    let mut raw = [0u8; 6];
    rng.fill_bytes(&mut raw);
    raw.iter()
        .map(|b| ALPHABET[(*b as usize) % ALPHABET.len()] as char)
        .collect()
}
