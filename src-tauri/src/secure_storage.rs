use std::{
    path::{Path, PathBuf},
    sync::{
        Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{AeadInOut, Generate, Key, KeyInit},
};
use isideload::util::{fs_storage::FsStorage, storage::SideloadingStorage};
use rootcause::prelude::*;
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Manager};
use tracing::warn;

use crate::error::AppError;

const KEYRING_SERVICE: &str = "iloader-zh";
const MASTER_KEY_ACCOUNT: &str = "vault_master_key";
const VAULT_MAGIC: &[u8; 4] = b"ILV1";
const NONCE_LEN: usize = 12;

static FORCE_DISABLE_KEYRING: AtomicBool = AtomicBool::new(false);
static MASTER_KEY_CACHE: OnceLock<Mutex<Option<[u8; 32]>>> = OnceLock::new();

#[tauri::command]
pub fn force_disable_keyring(force: bool) {
    FORCE_DISABLE_KEYRING.store(force, Ordering::Relaxed);

    if force {
        warn!("Keyring has been forcefully disabled by the user.");
    } else {
        let available = check_keyring_available();
        if !available {
            warn!("Keyring is not available and cannot be enabled.");
        }
    }
}

#[tauri::command]
pub fn keyring_available() -> bool {
    !FORCE_DISABLE_KEYRING.load(Ordering::Relaxed) && check_keyring_available()
}

fn master_key_cache() -> &'static Mutex<Option<[u8; 32]>> {
    MASTER_KEY_CACHE.get_or_init(|| Mutex::new(None))
}

fn get_or_init_master_key() -> Result<[u8; 32], AppError> {
    let cache = master_key_cache();
    {
        let guard = cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(key) = *guard {
            return Ok(key);
        }
    }

    let entry = keyring::Entry::new(KEYRING_SERVICE, MASTER_KEY_ACCOUNT).map_err(|e| {
        AppError::KeyringWithMessage(
            "Failed to create keyring entry for master key".into(),
            e.to_string(),
        )
    })?;

    let key = match entry.get_password() {
        Ok(hex_str) => {
            let decoded = hex::decode(hex_str.trim()).map_err(|e| {
                AppError::KeyringWithMessage(
                    "Stored master key in keyring is invalid hex".into(),
                    e.to_string(),
                )
            })?;
            let arr: [u8; 32] = decoded.try_into().map_err(|_| {
                AppError::Keyring("Stored master key in keyring has invalid length".into())
            })?;
            arr
        }
        Err(keyring::Error::NoEntry) => {
            let generated = Key::<Aes256Gcm>::generate();
            let mut arr = [0u8; 32];
            arr.copy_from_slice(generated.as_slice());
            let hex_str = hex::encode(arr);
            entry.set_password(&hex_str).map_err(|e| {
                AppError::KeyringWithMessage(
                    "Failed to store master key in keyring".into(),
                    e.to_string(),
                )
            })?;
            arr
        }
        Err(e) => {
            return Err(AppError::KeyringWithMessage(
                "Failed to read master key from keyring".into(),
                e.to_string(),
            ));
        }
    };

    let mut guard = cache
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *guard = Some(key);
    Ok(key)
}

fn check_keyring_available() -> bool {
    get_or_init_master_key().is_ok()
}

/// Local filesystem vault encrypted with AES-256-GCM using a single master key
/// stored in the OS keyring and cached in memory for the session.
pub struct EncryptedVaultStorage {
    vault_dir: PathBuf,
    master_key: [u8; 32],
}

impl EncryptedVaultStorage {
    pub fn new(app_data_dir: &Path, master_key: [u8; 32]) -> Result<Self, Report> {
        let vault_dir = app_data_dir.join("vault");
        std::fs::create_dir_all(&vault_dir)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&vault_dir, std::fs::Permissions::from_mode(0o700));
        }
        Ok(Self {
            vault_dir,
            master_key,
        })
    }

    fn key_path(&self, key: &str) -> PathBuf {
        let hash = Sha256::digest(key.as_bytes());
        self.vault_dir.join(format!("{}.enc", hex::encode(hash)))
    }
}

impl SideloadingStorage for EncryptedVaultStorage {
    fn store(&self, key: &str, value: &str) -> Result<(), Report> {
        self.store_data(key, value.as_bytes())
    }

    fn retrieve(&self, key: &str) -> Result<Option<String>, Report> {
        match self.retrieve_data(key)? {
            Some(bytes) => Ok(Some(
                String::from_utf8(bytes)
                    .map_err(|e| report!(e).context("Decrypted vault value is not valid UTF-8"))?,
            )),
            None => Ok(None),
        }
    }

    fn store_data(&self, key: &str, value: &[u8]) -> Result<(), Report> {
        let cipher_key = Key::<Aes256Gcm>::from(self.master_key);
        let cipher = Aes256Gcm::new(&cipher_key);
        let nonce = Nonce::generate();

        let mut buf = value.to_vec();
        cipher
            .encrypt_in_place(&nonce, key.as_bytes(), &mut buf)
            .map_err(|e| report!("Failed to encrypt vault entry: {}", e))?;

        let mut out = Vec::with_capacity(VAULT_MAGIC.len() + NONCE_LEN + buf.len());
        out.extend_from_slice(VAULT_MAGIC);
        out.extend_from_slice(nonce.as_slice());
        out.extend_from_slice(&buf);

        let path = self.key_path(key);
        let tmp_path = path.with_extension("enc.tmp");
        std::fs::write(&tmp_path, &out)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(0o600));
        }
        std::fs::rename(&tmp_path, &path)?;
        Ok(())
    }

    fn retrieve_data(&self, key: &str) -> Result<Option<Vec<u8>>, Report> {
        let path = self.key_path(key);
        let raw = match std::fs::read(&path) {
            Ok(data) => data,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(report!(e).context("Failed to read vault entry").into()),
        };

        let header_len = VAULT_MAGIC.len() + NONCE_LEN;
        if raw.len() < header_len || &raw[..VAULT_MAGIC.len()] != VAULT_MAGIC {
            return Err(report!("Invalid encrypted vault entry header").into());
        }

        let nonce = Nonce::try_from(&raw[VAULT_MAGIC.len()..header_len])
            .map_err(|e| report!("Invalid vault nonce: {}", e))?;
        let mut buf = raw[header_len..].to_vec();

        let cipher_key = Key::<Aes256Gcm>::from(self.master_key);
        let cipher = Aes256Gcm::new(&cipher_key);
        cipher
            .decrypt_in_place(&nonce, key.as_bytes(), &mut buf)
            .map_err(|e| report!("Failed to decrypt vault entry: {}", e))?;

        Ok(Some(buf))
    }

    fn delete(&self, key: &str) -> Result<(), Report> {
        let path = self.key_path(key);
        match std::fs::remove_file(&path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(report!(e).context("Failed to delete vault entry").into()),
        }
    }
}

pub fn create_sideloading_storage(
    app: &AppHandle,
) -> Result<Box<dyn SideloadingStorage>, AppError> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Misc(format!("Failed to get app data directory: {:?}", e)))?;

    if !FORCE_DISABLE_KEYRING.load(Ordering::Relaxed)
        && let Ok(master_key) = get_or_init_master_key()
    {
        let vault = EncryptedVaultStorage::new(&app_data_dir, master_key).map_err(|e| {
            AppError::Storage("Failed to initialize encrypted vault".into(), e.to_string())
        })?;
        return Ok(Box::new(vault));
    }

    warn!(
        "Keyring is not available, falling back to filesystem storage for sideloading data. This is insecure!"
    );
    Ok(Box::new(FsStorage::new(app_data_dir)))
}

fn account_password_key(email: &str) -> String {
    format!("account_password::{}", email.to_lowercase())
}

pub fn store_account_password(app: &AppHandle, email: &str, password: &str) -> Result<(), AppError> {
    if FORCE_DISABLE_KEYRING.load(Ordering::Relaxed) {
        return Err(AppError::Keyring(
            "Keyring is disabled; refusing to store Apple ID password on disk unencrypted".into(),
        ));
    }
    let master_key = get_or_init_master_key()?;
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Misc(format!("Failed to get app data directory: {:?}", e)))?;
    let vault = EncryptedVaultStorage::new(&app_data_dir, master_key).map_err(|e| {
        AppError::Storage("Failed to initialize encrypted vault".into(), e.to_string())
    })?;
    vault
        .store(&account_password_key(email), password)
        .map_err(|e| AppError::KeyringWithMessage("Failed to save credentials".into(), e.to_string()))
}

pub fn retrieve_account_password(app: &AppHandle, email: &str) -> Result<String, AppError> {
    if FORCE_DISABLE_KEYRING.load(Ordering::Relaxed) {
        return Err(AppError::Keyring(
            "Keyring is disabled; cannot decrypt stored credentials".into(),
        ));
    }
    let master_key = get_or_init_master_key()?;
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Misc(format!("Failed to get app data directory: {:?}", e)))?;
    let vault = EncryptedVaultStorage::new(&app_data_dir, master_key).map_err(|e| {
        AppError::Storage("Failed to initialize encrypted vault".into(), e.to_string())
    })?;
    vault
        .retrieve(&account_password_key(email))
        .map_err(|e| AppError::KeyringWithMessage("Failed to get credentials".into(), e.to_string()))?
        .ok_or_else(|| {
            AppError::Keyring(
                "No saved credentials found in encrypted vault. Please delete and re-add this account.".into(),
            )
        })
}

pub fn delete_account_password(app: &AppHandle, email: &str) -> Result<(), AppError> {
    if FORCE_DISABLE_KEYRING.load(Ordering::Relaxed) {
        return Ok(());
    }
    let master_key = get_or_init_master_key()?;
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Misc(format!("Failed to get app data directory: {:?}", e)))?;
    let vault = EncryptedVaultStorage::new(&app_data_dir, master_key).map_err(|e| {
        AppError::Storage("Failed to initialize encrypted vault".into(), e.to_string())
    })?;
    vault
        .delete(&account_password_key(email))
        .map_err(|e| AppError::KeyringWithMessage("Failed to delete credentials".into(), e.to_string()))
}

pub fn delete_anisette_state(app: &AppHandle) -> Result<bool, AppError> {
    let storage = create_sideloading_storage(app)?;
    let existed = storage
        .retrieve_data("anisette_state")
        .map_err(|e| AppError::Storage("Failed to check anisette state".into(), e.to_string()))?
        .is_some();
    if existed {
        storage.delete("anisette_state").map_err(|e| {
            AppError::Storage("Failed to delete anisette state".into(), e.to_string())
        })?;
    }
    Ok(existed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encrypted_vault_roundtrip_and_tamper_protection() {
        let temp_dir = std::env::temp_dir().join(format!("iloader-vault-test-{}", uuid::Uuid::new_v4()));
        let key = [0x42u8; 32];
        let vault = EncryptedVaultStorage::new(&temp_dir, key).expect("vault init");

        vault.store("user@icloud.com", "secret-pass").expect("store str");
        assert_eq!(
            vault.retrieve("user@icloud.com").expect("retrieve str"),
            Some("secret-pass".to_string())
        );

        let bin_key = "1c576bef/key";
        let payload = b"\x00\x01\x02\x03binary-secret";
        vault.store_data(bin_key, payload).expect("store data");
        assert_eq!(
            vault.retrieve_data(bin_key).expect("retrieve data"),
            Some(payload.to_vec())
        );

        // Wrong key must fail decryption
        let wrong_vault = EncryptedVaultStorage::new(&temp_dir, [0x99u8; 32]).expect("wrong vault");
        assert!(wrong_vault.retrieve_data(bin_key).is_err());

        // Delete removes entry
        vault.delete(bin_key).expect("delete");
        assert_eq!(vault.retrieve_data(bin_key).expect("retrieve after delete"), None);

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
