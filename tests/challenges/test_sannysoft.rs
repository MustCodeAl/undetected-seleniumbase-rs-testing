use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_sannysoft(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://bot.sannysoft.com").await?;
            // Verify that webdriver attribute test passes
            page.locator("#webdriver-result")
                .expect()
                .to_contain_text("missing")
                .await?;
            // Verify Chrome runtime test passes
            page.locator("#chrome-result")
                .expect()
                .to_contain_text("present")
                .await?;
            Ok(())
        })
        .await
}
