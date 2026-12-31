//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test test_user_agent`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn test_user_agent(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        let user_agent = sb.user_agent().await?;
        println!("\nUser Agent = \"{user_agent}\"");
        if user_agent.trim().is_empty() || !user_agent.contains("Mozilla/5.0") {
            return Err(SeleniumBaseError::assertion_failed(format!(
                "expected non-empty user agent containing 'Mozilla/5.0', got: {user_agent}"
            )));
        }
        Ok(())
    })
    .await
}
