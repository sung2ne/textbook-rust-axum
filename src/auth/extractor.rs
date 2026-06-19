use crate::domain::role::Role;

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: i64,
    pub email: String,
    pub role: Role,
}

impl AuthUser {
    pub fn from_claims(claims: Claims) -> Result<Self, AppError> {
        let user_id = claims.sub.parse::<i64>()
            .map_err(|_| AppError::Unauthorized)?;

        let role = claims.role.parse::<Role>()
            .map_err(|_| AppError::Unauthorized)?;

        Ok(Self {
            user_id,
            email: claims.email,
            role,
        })
    }

    pub fn is_admin(&self) -> bool {
        self.role == Role::Admin
    }
}
