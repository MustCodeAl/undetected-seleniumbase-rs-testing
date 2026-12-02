//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_upwork_cdp_mode`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_upwork_cdp_mode(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.upwork.com/nx/search/jobs/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[type=\"search\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[type=\"search\"]")
                .send_keys("WordPress\n")
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            let text = page.locator("[data-test=\"JobsList\"]").text().await?;
            println!("{}", text);
            page.screenshot().await?;
            Ok(())
        })
        .await
}
