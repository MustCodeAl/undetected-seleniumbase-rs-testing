use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_recaptcha(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://seleniumbase.io/apps/recaptcha").await?;
            page.solve_captcha().await?;
            page.locator("img#captcha-success")
                .expect()
                .to_be_visible()
                .await?;
            Ok(())
        })
        .await
}
