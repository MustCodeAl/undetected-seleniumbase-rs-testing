//! Real-time protocol streaming inspection under stealth mode.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};
use serde_json::json;

#[rstest]
#[tokio::test]
async fn test_bidi_stealth_stream(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let _: serde_json::Value = page.execute("Network.enable", json!({})).await?;
            let mut events = page.events();

            page.goto("https://nowsecure.nl").await?;

            if let Ok(Some(event)) =
                tokio::time::timeout(tokio::time::Duration::from_secs(5), events.next()).await
                && event.method.is_empty()
            {
                return Err(SeleniumBaseError::assertion_failed(
                    "CDP event method must not be empty",
                ));
            }

            Ok(())
        })
        .await
}
