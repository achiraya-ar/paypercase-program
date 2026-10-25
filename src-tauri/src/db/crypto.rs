use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD, Engine as _};
#[cfg(not(test))]
use encryptman_keyring::Vault;
use hkdf::Hkdf;
use sha2::Sha256;

#[cfg(test)]
use rand::RngExt;

const V2_PREFIX: &str = "enc:v2:";
const V1_PREFIX: &str = "enc:v1:";
const LEGACY_SALT_LEN: usize = 32;
const LEGACY_NONCE_LEN: usize = 12;
const LEGACY_KEY_LEN: usize = 32;
const LEGACY_KEY_INFO: &[u8] = b"paypercase/hosxp-settings/aes-256-gcm";

#[cfg(not(test))]
const KEYCHAIN_SERVICE: &str = "com.paypercase.app";
#[cfg(not(test))]
const KEYCHAIN_TARGET: &str = "hosxp-settings-master-key";
const ENCRYPTION_CONTEXT: &str = "hosxp-settings";

/// Encrypts HOSxP connection settings before they are written to SQLite.
pub struct SettingCipher {
    backend: Backend,
}

enum Backend {
    #[cfg(not(test))]
    Keychain(Vault),
    #[cfg(test)]
    Test(encryptman::MasterKey),
}

impl SettingCipher {
    pub fn new() -> Result<Self, String> {
        #[cfg(test)]
        {
            const TEST_KEY: [u8; 32] = [0x42; 32];
            return Ok(Self {
                backend: Backend::Test(encryptman::MasterKey::from_bytes(TEST_KEY)),
            });
        }

        #[cfg(not(test))]
        {
            let vault = Vault::new_with_target(KEYCHAIN_SERVICE, KEYCHAIN_TARGET)
                .map_err(|e| format!("ไม่สามารถเข้าถึง OS keychain ได้: {e}"))?;
            Ok(Self {
                backend: Backend::Keychain(vault),
            })
        }
    }

    pub fn encrypt(&self, value: &str) -> Result<String, String> {
        let payload = match &self.backend {
            #[cfg(not(test))]
            Backend::Keychain(vault) => vault
                .encrypt_with_context(ENCRYPTION_CONTEXT, value)
                .map_err(|e| format!("เข้ารหัสข้อมูลไม่สำเร็จ: {e}"))?,
            #[cfg(test)]
            Backend::Test(key) => encryptman::encrypt_with_context(key, ENCRYPTION_CONTEXT, value)
                .map_err(|e| format!("เข้ารหัสข้อมูลไม่สำเร็จ: {e}"))?,
        };
        Ok(format!("{V2_PREFIX}{payload}"))
    }

    pub fn decrypt(&self, value: &str) -> Result<String, String> {
        if let Some(payload) = value.strip_prefix(V2_PREFIX) {
            return match &self.backend {
                #[cfg(not(test))]
                Backend::Keychain(vault) => vault
                    .decrypt_with_context(ENCRYPTION_CONTEXT, payload)
                    .map_err(|e| format!("ถอดรหัสข้อมูลไม่สำเร็จ: {e}")),
                #[cfg(test)]
                Backend::Test(key) => {
                    encryptman::decrypt_with_context(key, ENCRYPTION_CONTEXT, payload)
                        .map_err(|e| format!("ถอดรหัสข้อมูลไม่สำเร็จ: {e}"))
                }
            };
        }

        if value.starts_with(V1_PREFIX) {
            return decrypt_legacy(value);
        }

        Ok(value.to_string())
    }

    pub fn needs_migration(value: &str) -> bool {
        value.starts_with(V1_PREFIX)
    }

    pub fn is_encrypted(value: &str) -> bool {
        value.starts_with(V1_PREFIX) || value.starts_with(V2_PREFIX)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Legacy v1 format: HKDF key derived from the database path.
// Kept only so existing installations can read and re-encrypt their settings.
// ─────────────────────────────────────────────────────────────────────────────

struct LegacyEncryptedValue {
    salt: String,
    nonce: String,
    ciphertext: String,
}

impl LegacyEncryptedValue {
    fn from_storage_string(value: &str) -> Option<Self> {
        let payload = value.strip_prefix(V1_PREFIX)?;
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

fn legacy_master_secret() -> Vec<u8> {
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

fn legacy_derive_key(salt: &[u8]) -> Result<[u8; LEGACY_KEY_LEN], String> {
    let hk = Hkdf::<Sha256>::new(Some(salt), &legacy_master_secret());
    let mut key = [0u8; LEGACY_KEY_LEN];
    hk.expand(LEGACY_KEY_INFO, &mut key)
        .map_err(|_| "ไม่สามารถสร้างกุญแจเข้ารหัสได้".to_string())?;
    Ok(key)
}

fn decrypt_legacy(value: &str) -> Result<String, String> {
    let encrypted = LegacyEncryptedValue::from_storage_string(value)
        .ok_or_else(|| "รูปแบบข้อมูลเข้ารหัสเดิมไม่ถูกต้อง".to_string())?;

    let salt = STANDARD
        .decode(encrypted.salt)
        .map_err(|e| format!("ถอดรหัส salt ไม่สำเร็จ: {e}"))?;
    let nonce = STANDARD
        .decode(encrypted.nonce)
        .map_err(|e| format!("ถอดรหัส nonce ไม่สำเร็จ: {e}"))?;
    let ciphertext = STANDARD
        .decode(encrypted.ciphertext)
        .map_err(|e| format!("ถอดรหัส ciphertext ไม่สำเร็จ: {e}"))?;

    if salt.len() != LEGACY_SALT_LEN {
        return Err("ข้อมูล salt มีขนาดไม่ถูกต้อง".to_string());
    }
    if nonce.len() != LEGACY_NONCE_LEN {
        return Err("ข้อมูล nonce มีขนาดไม่ถูกต้อง".to_string());
    }

    let key = legacy_derive_key(&salt)?;
    let cipher =
        Aes256Gcm::new_from_slice(&key).map_err(|e| format!("ไม่สามารถเตรียมตัวถอดรหัสได้: {e}"))?;
    let plaintext = cipher
        .decrypt(Nonce::from_slice(&nonce), ciphertext.as_ref())
        .map_err(|e| format!("ถอดรหัสข้อมูลไม่สำเร็จ: {e}"))?;

    String::from_utf8(plaintext).map_err(|e| format!("ข้อมูลหลังถอดรหัสไม่ใช่ UTF-8: {e}"))
}

#[cfg(test)]
pub(crate) fn encrypt_legacy_for_tests(value: &str) -> Result<String, String> {
    encrypt_legacy(value)
}

#[cfg(test)]
fn encrypt_legacy(value: &str) -> Result<String, String> {
    let mut salt = [0u8; LEGACY_SALT_LEN];
    let mut nonce = [0u8; LEGACY_NONCE_LEN];
    let mut rng = rand::rng();
    rng.fill(&mut salt);
    rng.fill(&mut nonce);

    let key = legacy_derive_key(&salt)?;
    let cipher =
        Aes256Gcm::new_from_slice(&key).map_err(|e| format!("ไม่สามารถเตรียมตัวเข้ารหัสได้: {e}"))?;
    let ciphertext = cipher
        .encrypt(Nonce::from_slice(&nonce), value.as_bytes())
        .map_err(|e| format!("เข้ารหัสข้อมูลไม่สำเร็จ: {e}"))?;

    Ok(format!(
        "{V1_PREFIX}{}:{}:{}",
        STANDARD.encode(salt),
        STANDARD.encode(nonce),
        STANDARD.encode(ciphertext)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cipher() -> SettingCipher {
        SettingCipher::new().unwrap()
    }

    #[test]
    fn v2_roundtrip() {
        let cipher = cipher();
        let encrypted = cipher.encrypt("server-01").unwrap();
        assert!(encrypted.starts_with(V2_PREFIX));

        let decrypted = cipher.decrypt(&encrypted).unwrap();
        assert_eq!(decrypted, "server-01");
    }

    #[test]
    fn v2_uses_a_fresh_nonce() {
        let cipher = cipher();
        let first = cipher.encrypt("same-password").unwrap();
        let second = cipher.encrypt("same-password").unwrap();
        assert_ne!(first, second);
    }

    #[test]
    fn legacy_v1_still_decrypts() {
        let cipher = cipher();
        let legacy = encrypt_legacy("legacy-secret").unwrap();
        assert!(SettingCipher::needs_migration(&legacy));
        assert_eq!(cipher.decrypt(&legacy).unwrap(), "legacy-secret");
    }

    #[test]
    fn plaintext_passthrough_for_backward_compatibility() {
        let cipher = cipher();
        assert_eq!(cipher.decrypt("plain-value").unwrap(), "plain-value");
    }

    #[test]
    fn malformed_v2_fails() {
        let cipher = cipher();
        assert!(cipher.decrypt("enc:v2:not-valid-base64").is_err());
    }
}
