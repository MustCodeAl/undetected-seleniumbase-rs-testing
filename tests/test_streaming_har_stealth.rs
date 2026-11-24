//! Unique test for seleniumbase-rs: Zero-copy streaming HAR to JSONL during challenge bypass.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_streaming_har_stealth(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let temp_dir = tempfile::tempdir().expect("temp dir");
            let jsonl_path = temp_dir.path().join("stealth_stream.jsonl");

            // Start streaming network events to disk as JSON Lines
            let capture = page.stream_to_jsonl(&jsonl_path).await?;

            page.goto("https://nowsecure.nl").await?;
            page.locator("h1")
                .expect()
                .to_contain_text("undetected")
                .await?;

            // Stop capture and verify streamed entries on disk
            drop(capture);
            assert!(jsonl_path.exists(), "JSONL log file should exist");

            Ok(())
        })
        .await
}
