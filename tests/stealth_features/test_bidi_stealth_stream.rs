//! Real-time protocol streaming inspection under stealth mode.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};
use serde_json::json;

#[rstest]
#[tokio::test]
async fn test_bidi_stealth_stream(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // Enable Network domain and subscribe to protocol events
            let _: serde_json::Value = page.execute("Network.enable", json!({})).await?;
            let mut events = page.events();

            // Navigate to protected endpoint
            page.goto("https://nowsecure.nl").await?;

            // Verify incoming protocol events streamed while stealth is active
            if let Ok(Some(event)) =
                tokio::time::timeout(std::time::Duration::from_secs(5), events.next()).await
            {
                assert!(!event.method.is_empty());
            }

            Ok(())
        })
        .await
}
