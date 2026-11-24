use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_nowsecure(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://nowsecure.nl").await?;
            page.locator("h1")
                .expect()
                .to_contain_text("OH YEAH, you're pretty undetected")
                .await?;
            Ok(())
        })
        .await
}
