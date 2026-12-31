//! Zero-copy HAR recording during stealth navigation.

use seleniumbase_rs::sb_cdp::Har;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn test_streaming_har_stealth(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let temp_dir = tempfile::tempdir()?;
            let har_path = temp_dir.path().join("stealth_stream.har");

            let recorder = page.start_har().await?;

            page.goto("https://bot.sannysoft.com").await?;
            page.locator("#webdriver-result")
                .expect()
                .to_contain_text("missing")
                .await?;

            let har = recorder.finish().await?;
            har.save(&har_path)?;
            if !har_path.exists() {
                return Err(SeleniumBaseError::assertion_failed(
                    "HAR log file should exist",
                ));
            }
            let saved = Har::load(&har_path)?;
            if saved.log.entries.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "captured HAR file must contain at least one network entry",
                ));
            }

            Ok(())
        })
        .await
}
