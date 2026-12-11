use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_sannysoft(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://bot.sannysoft.com").await?;
            page.locator("#webdriver-result")
                .expect()
                .to_contain_text("missing")
                .await?;
            page.locator("#chrome-result")
                .expect()
                .to_contain_text("present")
                .await?;
            Ok(())
        })
        .await
}
