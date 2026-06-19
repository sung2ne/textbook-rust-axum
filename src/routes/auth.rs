use axum::{extract::State, http::StatusCode, Json};

use crate::domain::user::{SignupInput, UserResponse};
use crate::error::AppError;
use crate::state::AppState;

pub async fn signup(
    State(state): State<AppState>,
    Json(input): Json<SignupInput>,
) -> Result<(StatusCode, Json<UserResponse>), AppError> {
    let user = state.users_service.signup(input).await?;
    Ok((StatusCode::CREATED, Json(UserResponse::from(user))))
}
