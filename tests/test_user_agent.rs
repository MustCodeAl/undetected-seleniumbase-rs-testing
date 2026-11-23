//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test test_user_agent`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb, Sb};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn test_user_agent(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        let user_agent = sb.user_agent().await?;
        println!("{}", format!("\nUser Agent = \"{}\"", user_agent));
        Ok(())
    })
    .await
}
