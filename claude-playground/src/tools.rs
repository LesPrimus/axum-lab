//! What Claude can do. Each input struct becomes a JSON schema, and its doc comments become the
//! descriptions that Claude reads.

use anthropic::types::messages::{Tool, ToolResultBlockParam, ToolUseBlock};
use chrono::NaiveDate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::db::Db;

#[derive(Debug, Deserialize, JsonSchema)]
struct FindUsers {
    /// Part of a name or email, case-insensitive. Leave out to list all users.
    search: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct CountSignups {
    /// First day to count (UTC, inclusive). Leave out for no lower bound.
    from: Option<NaiveDate>,
    /// Last day to count (UTC, inclusive). Leave out for no upper bound.
    to: Option<NaiveDate>,
}

#[derive(Debug, Deserialize, JsonSchema)]
struct ListTodos {
    /// Only todos of the user with this id. Leave out for all users.
    user_id: Option<i64>,
    /// true for completed todos, false for open ones. Leave out for both.
    completed: Option<bool>,
}

pub fn definitions() -> [Tool; 3] {
    [
        Tool::for_type::<FindUsers>("find_users").description(
            "Find users by name or email. Returns the newest 50 matches, and `total`, the number \
             of all matches.",
        ),
        Tool::for_type::<CountSignups>("count_signups")
            .description("Count the users created in a range of days."),
        Tool::for_type::<ListTodos>("list_todos").description(
            "List todos with their owner's id and name. Returns the newest 50 matches, and \
             `total`, the number of all matches. To filter by a user's name, get their id from \
             find_users first.",
        ),
    ]
}

/// Runs one tool call. Failures go back to Claude as error results, so that it can recover.
pub async fn run(db: &Db, call: &ToolUseBlock) -> ToolResultBlockParam {
    match dispatch(db, call).await {
        Ok(json) => call.result(json),
        Err(error) => {
            eprintln!("  [{} failed: {error:#}]", call.name);
            call.error_result(match error {
                ToolError::Db(_) => "The database query failed.".to_string(),
                error => error.to_string(),
            })
        }
    }
}

#[derive(Debug, thiserror::Error)]
enum ToolError {
    #[error("unknown tool")]
    UnknownTool,
    #[error("invalid input: {0}")]
    Input(String),
    #[error("database error: {0}")]
    Db(#[from] sqlx::Error),
    #[error("unable to serialize the result: {0}")]
    Json(#[from] serde_json::Error),
}

async fn dispatch(db: &Db, call: &ToolUseBlock) -> Result<String, ToolError> {
    match call.name.as_str() {
        "find_users" => {
            let input: FindUsers = parse(call)?;
            to_json(&db.find_users(input.search.as_deref()).await?)
        }
        "count_signups" => {
            let input: CountSignups = parse(call)?;
            let count = db.count_signups(input.from, input.to).await?;
            to_json(&serde_json::json!({ "count": count }))
        }
        "list_todos" => {
            let input: ListTodos = parse(call)?;
            to_json(&db.list_todos(input.user_id, input.completed).await?)
        }
        _ => Err(ToolError::UnknownTool),
    }
}

/// Parses the input, and prints the call so that you can watch the agent work.
fn parse<T: serde::de::DeserializeOwned + std::fmt::Debug>(
    call: &ToolUseBlock,
) -> Result<T, ToolError> {
    let input = call
        .parse_input::<T>()
        .map_err(|error| ToolError::Input(error.to_string()))?;
    eprintln!("  [{input:?}]");
    Ok(input)
}

fn to_json(value: &impl Serialize) -> Result<String, ToolError> {
    Ok(serde_json::to_string(value)?)
}
