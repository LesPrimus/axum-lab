use argon2::Argon2;
use argon2::password_hash::{self, PasswordHasher, phc};
use std::fmt;

#[derive(Debug, thiserror::Error)]
pub enum HashError {
    #[error("hashing failed: {0}")]
    Hash(#[from] password_hash::Error),

    #[error("hashing task failed: {0}")]
    Task(#[from] tokio::task::JoinError),
}

/// An Argon2id hash in PHC string format, which includes its salt and parameters.
///
/// It can only be built by hashing, so a plaintext password can't be stored by mistake.
pub struct PasswordHash(String);

impl PasswordHash {
    /// Hashes on the blocking pool, because Argon2 is deliberately CPU-heavy.
    pub async fn new(password: String) -> Result<Self, HashError> {
        tokio::task::spawn_blocking(move || {
            let hash: phc::PasswordHash = Argon2::default().hash_password(password.as_bytes())?;
            Ok(Self(hash.to_string()))
        })
        .await?
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for PasswordHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PasswordHash(<redacted>)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use argon2::password_hash::PasswordVerifier;

    #[tokio::test]
    async fn test_hash_verifies_only_the_right_password() {
        let hash = PasswordHash::new("correct horse".to_string())
            .await
            .unwrap();
        assert!(hash.as_str().starts_with("$argon2id$"));

        let parsed = phc::PasswordHash::new(hash.as_str()).unwrap();
        let argon2 = Argon2::default();
        assert!(argon2.verify_password(b"correct horse", &parsed).is_ok());
        assert!(argon2.verify_password(b"wrong horse", &parsed).is_err());
    }

    #[tokio::test]
    async fn test_same_password_gets_different_hashes() {
        let first = PasswordHash::new("correct horse".to_string())
            .await
            .unwrap();
        let second = PasswordHash::new("correct horse".to_string())
            .await
            .unwrap();
        assert_ne!(first.as_str(), second.as_str());
    }
}
