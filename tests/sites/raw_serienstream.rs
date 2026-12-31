//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_serienstream`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_serienstream(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://serienstream.to/serie/24/staffel-1/episode-1";
            page.goto(url).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(4.0)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            let title = page.title().await?;
            let lower_title = title.to_ascii_lowercase();
            if title.trim().is_empty()
                || lower_title.contains("just a moment")
                || lower_title.contains("attention required")
            {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "serienstream stayed on an empty or challenge page: {title}"
                )));
            }
            let body = page.locator("body").text().await?;
            if body.trim().is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "serienstream page body must not be empty",
                ));
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
