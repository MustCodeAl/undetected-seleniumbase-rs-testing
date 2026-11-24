//! Unique test for seleniumbase-rs: AI Markdown extraction on protected pages.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_ai_stealth_extraction(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://bot.sannysoft.com").await?;

            // Extract page content directly into clean LLM-ready markdown
            let md = page.markdown().await?;
            assert!(!md.is_empty(), "Extracted markdown must not be empty");
            assert!(
                md.contains("Sannysoft") || md.contains("webdriver") || md.contains("Test"),
                "Markdown should contain page headers"
            );

            Ok(())
        })
        .await
}
