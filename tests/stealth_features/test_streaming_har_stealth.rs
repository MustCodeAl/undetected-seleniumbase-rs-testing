//! Unique test for seleniumbase-rs: Zero-copy HAR recording during challenge bypass.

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

            page.goto("https://nowsecure.nl").await?;
            page.locator("h1")
                .expect()
                .to_contain_text("undetected")
                .await?;

            let har = recorder.finish().await?;
            har.save(&har_path)?;
            if !har_path.exists() {
                return Err(SeleniumBaseError::assertion_failed(
                    "HAR log file should exist",
                ));
            }

            Ok(())
        })
        .await
}
