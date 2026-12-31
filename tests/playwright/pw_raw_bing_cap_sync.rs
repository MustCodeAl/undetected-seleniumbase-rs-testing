//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test pw_raw_bing_cap_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_bing_cap_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.bing.com/turing/captcha/challenge")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            let body = page.locator("body").text().await?;
            let lower = body.to_ascii_lowercase();
            if body.trim().is_empty()
                || lower.contains("one last step")
                || lower.contains("please solve the challenge")
            {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "Bing page remained empty or blocked on challenge wall: {body}"
                )));
            }
            Ok(())
        })
        .await
}
