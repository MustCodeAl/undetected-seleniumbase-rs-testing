use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn test_turnstile(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp.run(async |page| {
        page.goto("https://seleniumbase.io/apps/turnstile").await?;
        // Solve or verify Turnstile widget
        if let Ok(iframe) = page.locator("iframe").first().await {
            let _ = iframe.click().await;
        }
        page.locator("#success-message")
            .expect()
            .to_be_visible()
            .await?;
        Ok(())
    })
    .await
}
