//! Unique test for seleniumbase-rs: Page content extraction on protected pages.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn test_ai_stealth_extraction(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://bot.sannysoft.com").await?;

            let html = page.content().await?;
            if html.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "Extracted content must not be empty",
                ));
            }
            if !(html.contains("Sannysoft") || html.contains("webdriver") || html.contains("Test"))
            {
                return Err(SeleniumBaseError::assertion_failed(
                    "Content should contain page headers",
                ));
            }

            Ok(())
        })
        .await
}
