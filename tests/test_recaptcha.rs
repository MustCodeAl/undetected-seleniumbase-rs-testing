use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_recaptcha(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://seleniumbase.io/apps/recaptcha").await?;
            page.locator("#checkbox").click().await?;
            page.locator("#status")
                .expect()
                .to_contain_text("Verified")
                .await?;
            Ok(())
        })
        .await
}
