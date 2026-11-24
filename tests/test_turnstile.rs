use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_turnstile(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://seleniumbase.io/apps/turnstile").await?;
            // Solve or verify Turnstile widget
            let iframe = page.locator("iframe").first();
            let _ = iframe.click().await;
            page.locator("#success-message")
                .expect()
                .to_be_visible()
                .await?;
            Ok(())
        })
        .await
}
