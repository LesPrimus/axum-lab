//! Ask questions about the axum-basics database in plain language.
//!
//! ```sh
//! cargo run -p claude-playground -- "How many users signed up this week?"
//! cargo run -p claude-playground      # interactive, remembers the conversation
//! ```
//!
//! Set `ASK_DB_MODEL`, for example to `claude-haiku-5-5`, to use another model.

mod agent;
mod db;
mod tools;

use std::io::{self, Write};

use agent::Agent;
use anyhow::Context;
use db::Db;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::from_path(concat!(env!("CARGO_MANIFEST_DIR"), "/.env")).ok();

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let db = Db::connect_read_only(&database_url)
        .await
        .context("unable to connect to postgres")?;
    let mut agent = Agent::new(anthropic::Client::from_env()?, db);
    if let Ok(model) = std::env::var("ASK_DB_MODEL") {
        agent = agent.model(model);
    }

    let question = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    if !question.is_empty() {
        println!("{}", agent.ask(&question).await?);
        return Ok(());
    }

    println!("Ask about users and todos. Ctrl-D to quit.");
    loop {
        print!("> ");
        io::stdout().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            return Ok(());
        }
        let question = line.trim();
        if question.is_empty() {
            continue;
        }
        match agent.ask(question).await {
            Ok(answer) => println!("{answer}\n"),
            Err(error) => eprintln!("error: {error:#}\n"),
        }
    }
}
