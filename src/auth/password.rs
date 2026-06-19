use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

/// 평문 비밀번호를 argon2id로 해싱합니다.
pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2.hash_password(password.as_bytes(), &salt)?;
    Ok(hash.to_string())
}

/// 저장된 해시와 입력 비밀번호가 일치하는지 검증합니다.
pub fn verify_password(password: &str, hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(hash)?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

/// 해시가 bcrypt 형식인지 확인합니다.
pub fn is_bcrypt_hash(hash: &str) -> bool {
    hash.starts_with("$2b$") || hash.starts_with("$2a$") || hash.starts_with("$2y$")
}

/// bcrypt 해시를 검증합니다.
pub fn verify_bcrypt(password: &str, hash: &str) -> Result<bool, bcrypt::BcryptError> {
    bcrypt::verify(password, hash)
}

/// 로그인 시 호출: 해시 포맷을 감지하고, bcrypt면 검증 후 재해싱 필요 여부를 반환합니다.
pub struct VerifyResult {
    pub is_valid: bool,
    pub needs_rehash: bool,
    pub new_hash: Option<String>,
}

pub fn verify_and_maybe_rehash(
    password: &str,
    stored_hash: &str,
) -> Result<VerifyResult, String> {
    if is_bcrypt_hash(stored_hash) {
        // bcrypt 해시인 경우
        let is_valid = verify_bcrypt(password, stored_hash)
            .map_err(|e| e.to_string())?;

        if is_valid {
            // 검증 성공 → argon2로 재해싱
            let new_hash = hash_password(password)
                .map_err(|e| e.to_string())?;

            Ok(VerifyResult {
                is_valid: true,
                needs_rehash: true,
                new_hash: Some(new_hash),
            })
        } else {
            Ok(VerifyResult {
                is_valid: false,
                needs_rehash: false,
                new_hash: None,
            })
        }
    } else {
        // argon2 해시인 ��우 (이미 이관됨)
        let is_valid = verify_password(password, stored_hash)
            .map_err(|e| e.to_string())?;

        Ok(VerifyResult {
            is_valid,
            needs_rehash: false,
            new_hash: None,
        })
    }
}
