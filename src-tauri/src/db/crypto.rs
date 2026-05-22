use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use hkdf::Hkdf;
use rand::RngExt;
use sha2::Sha256;

const ENCRYPTED_PREFIX: &str = "enc:v1:";
const SALT_LEN: usize = 32;
const NONCE_LEN: usize = 12;
const KEY_LEN: usize = 32;
const KEY_INFO: &[u8] = b"paypercase/hosxp-settings/aes-256-gcm";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncryptedValue {
    pub salt: String,
    pub nonce: String,
    pub ciphertext: String,
}

impl EncryptedValue {
    pub fn to_storage_string(&self) -> String {
        format!(
            "{ENCRYPTED_PREFIX}{}:{}:{}",
            self.salt, self.nonce, self.ciphertext
        )
    }

    pub fn from_storage_string(value: &str) -> Option<Self> {
        let payload = value.strip_prefix(ENCRYPTED_PREFIX)?;
        let mut parts = payload.split(':');
        let salt = parts.next()?.to_string();
        let nonce = parts.next()?.to_string();
        let ciphertext = parts.next()?.to_string();

        if parts.next().is_some() {
            return None;
        }

        Some(Self {
            salt,
            nonce,
            ciphertext,
        })
    }
}

fn derive_master_secret() -> Vec<u8> {
    if let Some(data_dir) = dirs::data_dir() {
        return data_dir
            .join("PayPerCase")
            .join("paypercase.db")
            .to_string_lossy()
            .into_owned()
            .into_bytes();
    }

    b"paypercase.db".to_vec()
}

fn derive_key(salt: &[u8]) -> Result<[u8; KEY_LEN], String> {
    let hk = Hkdf::<Sha256>::new(Some(salt), &derive_master_secret());
    let mut key = [0u8; KEY_LEN];
    hk.expand(KEY_INFO, &mut key)
        .map_err(|_| "ไม่สามารถสร้างกุญแจเข้ารหัสได้".to_string())?;
    Ok(key)
}

pub fn encrypt_setting(value: &str) -> Result<String, String> {
    let mut salt = [0u8; SALT_LEN];
    let mut nonce = [0u8; NONCE_LEN];
    let mut rng = rand::rng();
    rng.fill(&mut salt);
    rng.fill(&mut nonce);

    let key = derive_key(&salt)?;
    let cipher =
        Aes256Gcm::new_from_slice(&key).map_err(|e| format!("ไม่สามารถเตรียมตัวเข้ารหัสได้: {e}"))?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), value.as_bytes())
        .map_err(|e| format!("เข้ารหัสข้อมูลไม่สำเร็จ: {e}"))?;

    Ok(EncryptedValue {
        salt: STANDARD.encode(salt),
        nonce: STANDARD.encode(nonce),
        ciphertext: STANDARD.encode(ciphertext),
    }
    .to_storage_string())
}

pub fn decrypt_setting(value: &str) -> Result<String, String> {
    let Some(encrypted) = EncryptedValue::from_storage_string(value) else {
        return Ok(value.to_string());
    };

    let salt = STANDARD
        .decode(encrypted.salt)
        .map_err(|e| format!("ถอดรหัส salt ไม่สำเร็จ: {e}"))?;
    let nonce = STANDARD
        .decode(encrypted.nonce)
        .map_err(|e| format!("ถอดรหัส nonce ไม่สำเร็จ: {e}"))?;
    let ciphertext = STANDARD
        .decode(encrypted.ciphertext)
        .map_err(|e| format!("ถอดรหัส ciphertext ไม่สำเร็จ: {e}"))?;

    if nonce.len() != NONCE_LEN {
        return Err("ข้อมูล nonce มีขนาดไม่ถูกต้อง".to_string());
    }

    let key = derive_key(&salt)?;
    let cipher =
        Aes256Gcm::new_from_slice(&key).map_err(|e| format!("ไม่สามารถเตรียมตัวถอดรหัสได้: {e}"))?;
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce), ciphertext.as_ref())
        .map_err(|e| format!("ถอดรหัสข้อมูลไม่สำเร็จ: {e}"))?;

    String::from_utf8(plaintext).map_err(|e| format!("ข้อมูลหลังถอดรหัสไม่ใช่ UTF-8: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypt_and_decrypt_roundtrip() {
        let original = "server-01";
        let encrypted = encrypt_setting(original).unwrap();
        assert!(encrypted.starts_with(ENCRYPTED_PREFIX));

        let decrypted = decrypt_setting(&encrypted).unwrap();
        assert_eq!(decrypted, original);
    }

    #[test]
    fn decrypt_plaintext_for_backward_compatibility() {
        let plaintext = "legacy-value";
        let decrypted = decrypt_setting(plaintext).unwrap();
        assert_eq!(decrypted, plaintext);
    }
}
