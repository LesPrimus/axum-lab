use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};

// No Debug or Serialize: either could leak the plaintext password.
#[derive(Deserialize, Validate)]
pub struct CreateUser {
    #[validate(
        length(max = 100, message = "must be at most 100 characters"),
        custom(function = "not_blank")
    )]
    pub name: String,
    #[validate(email(message = "must be a valid email"))]
    pub email: String,
    // Keep the message: validator's default one includes the rejected value.
    #[validate(length(min = 12, max = 128, message = "must be 12 to 128 characters"))]
    pub password: String,
}

/// Bulk-created users have no password until they set one.
#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct BulkCreateUser {
    #[validate(
        length(max = 100, message = "must be at most 100 characters"),
        custom(function = "not_blank")
    )]
    pub name: String,
    #[validate(email(message = "must be a valid email"))]
    pub email: String,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct UpdateUser {
    #[validate(
        length(max = 100, message = "must be at most 100 characters"),
        custom(function = "not_blank")
    )]
    pub name: Option<String>,
    #[validate(email(message = "must be a valid email"))]
    pub email: Option<String>,
}

fn not_blank(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        return Err(ValidationError::new("blank").with_message("must not be blank".into()));
    }
    Ok(())
}
