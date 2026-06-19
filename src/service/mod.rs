pub mod error;
pub mod post;
pub mod comment;
pub mod user;

fn check_ownership(
    resource_author_id: i64,
    requester_id: i64,
    requester_role: &crate::domain::role::Role,
) -> Result<(), error::ServiceError> {
    if resource_author_id == requester_id
        || *requester_role == crate::domain::role::Role::Admin
    {
        Ok(())
    } else {
        Err(error::ServiceError::Forbidden)
    }
}
