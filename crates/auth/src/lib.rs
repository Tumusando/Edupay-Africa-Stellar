use argon2::password_hash::{SaltString, rand_core::OsRng};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use edupay_domain::Role;
use thiserror::Error;
#[derive(Debug, Error)]
pub enum AuthError {
    #[error("password hashing failed")]
    Hash,
    #[error("invalid credentials")]
    Invalid,
}
pub fn hash_password(password: &str) -> Result<String, AuthError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|_| AuthError::Hash)
}
pub fn verify_password(password: &str, encoded: &str) -> Result<(), AuthError> {
    let h = PasswordHash::new(encoded).map_err(|_| AuthError::Invalid)?;
    Argon2::default()
        .verify_password(password.as_bytes(), &h)
        .map_err(|_| AuthError::Invalid)
}
#[derive(Debug, Clone)]
pub struct Principal {
    pub user_id: uuid::Uuid,
    pub roles: Vec<Role>,
    pub institution_id: Option<uuid::Uuid>,
}
impl Principal {
    pub fn can_access_institution(&self, id: uuid::Uuid) -> bool {
        self.roles.contains(&Role::PlatformAdmin) || self.institution_id == Some(id)
    }
    pub fn can_access_student(&self, _: uuid::Uuid, linked: bool) -> bool {
        self.roles.contains(&Role::PlatformAdmin)
            || self.roles.contains(&Role::InstitutionStaff)
            || self.roles.contains(&Role::InstitutionFinanceAdmin)
            || linked
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn passwords() {
        let h = hash_password("secret").unwrap();
        assert!(verify_password("secret", &h).is_ok());
        assert!(verify_password("bad", &h).is_err());
    }
}
use sha2::{Digest, Sha256};
use uuid::Uuid;
pub fn session_token() -> String {
    Uuid::new_v4().to_string() + &Uuid::new_v4().to_string()
}
pub fn token_hash(token: &str) -> String {
    Sha256::digest(token.as_bytes())
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect()
}
pub const SESSION_COOKIE: &str = "edupay_session";
