//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_upwork_cdp_mode`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_upwork_cdp_mode(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.upwork.com/nx/search/jobs/").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[type=\"search\"]").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[type=\"search\"]")
                .send_keys("WordPress\n")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            let text = page.locator("[data-test=\"JobsList\"]").text().await?;
            if text.trim().is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected non-empty Upwork jobs list text",
                ));
            }
            println!("{text}");
            page.screenshot().await?;
            Ok(())
        })
        .await
}
