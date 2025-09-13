use anyhow::Result;
use chacha20poly1305::{
    aead::{Aead, KeyInit},
    XChaCha20Poly1305, XNonce,
};
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};

pub fn derive_key_from_password(password: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(password);
    let res = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&res);
    key
}

/// Encrypt a message returning the full payload (nonce + ciphertext)
pub fn encrypt_message(password: &str, plaintext: &[u8]) -> Result<Vec<u8>> {
    let key_bytes = derive_key_from_password(password.as_bytes());
    let key = chacha20poly1305::Key::from_slice(&key_bytes);
    let cipher = XChaCha20Poly1305::new(key);

    // 24-byte nonce for XChaCha20
    let mut nonce_bytes = [0u8; 24];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = XNonce::from_slice(&nonce_bytes);
    
    let ciphertext = cipher.encrypt(nonce, plaintext)
        .map_err(|e| anyhow::anyhow!("Encryption failed: {}", e))?;

    // Return nonce + ciphertext as payload
    let mut payload = Vec::new();
    payload.extend_from_slice(&nonce_bytes);
    payload.extend_from_slice(&ciphertext);
    Ok(payload)
}

/// Decrypt a message from payload (nonce + ciphertext)
pub fn decrypt_message(password: &str, payload: &[u8]) -> Result<Vec<u8>> {
    if payload.len() < 24 {
        return Err(anyhow::anyhow!("Payload too small"));
    }
    
    let (nonce_bytes, ciphertext) = payload.split_at(24);
    let key_bytes = derive_key_from_password(password.as_bytes());
    let key = chacha20poly1305::Key::from_slice(&key_bytes);
    let cipher = XChaCha20Poly1305::new(key);
    let nonce = XNonce::from_slice(nonce_bytes);
    
    let plaintext = cipher.decrypt(nonce, ciphertext)
        .map_err(|e| anyhow::anyhow!("Decryption failed: {}", e))?;
    Ok(plaintext)
}

// Helper functions for compatibility
pub fn encrypt_payload(password: &[u8], plaintext: &[u8]) -> Result<(Vec<u8>, [u8; 24])> {
    let password_str = std::str::from_utf8(password)?;
    let payload = encrypt_message(password_str, plaintext)?;
    
    let mut nonce = [0u8; 24];
    nonce.copy_from_slice(&payload[..24]);
    let ciphertext = payload[24..].to_vec();
    
    Ok((ciphertext, nonce))
}

pub fn decrypt_payload(password: &[u8], nonce_bytes: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>> {
    let mut payload = Vec::new();
    payload.extend_from_slice(nonce_bytes);
    payload.extend_from_slice(ciphertext);
    
    let password_str = std::str::from_utf8(password)?;
    decrypt_message(password_str, &payload)
}



