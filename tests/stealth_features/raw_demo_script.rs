//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_demo_script`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_demo_script(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        let url = "https://httpbin.org/user-agent";
        sb.goto(url).await?;
        let body = sb.text("body").await?;
        println!("\n\nUser-Agent response: {body}\n\n");
        if !body.contains("user-agent") || !body.contains("Mozilla/5.0") {
            return Err(SeleniumBaseError::assertion_failed(format!(
                "expected httpbin user-agent JSON containing Mozilla/5.0, got: {body}"
            )));
        }
        let is_headless = std::env::var("SB_HEADLESS")
            .is_ok_and(|val| val.eq_ignore_ascii_case("true") || val == "1");
        if !is_headless && body.contains("HeadlessChrome") {
            return Err(SeleniumBaseError::assertion_failed(format!(
                "headed run reported HeadlessChrome user-agent: {body}"
            )));
        }
        Ok(())
    })
    .await
}
