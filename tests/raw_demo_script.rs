//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_demo_script`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_demo_script(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // SB(test=True): the browser settings come from the SB_* variables and the settings file
        let url = "https://my-user-agent.com/";
        sb.goto(url).await?;
        sb.highlight("#ua_string").await?;
        let user_agent_detected = sb.text("#ua_string").await?;
        println!("{}", format!("\n\nUser-Agent: {}\n\n", user_agent_detected));
        Ok(())
    })
    .await
}
