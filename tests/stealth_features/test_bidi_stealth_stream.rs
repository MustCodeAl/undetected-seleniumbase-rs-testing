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

            page.goto("https://bot.sannysoft.com").await?;

            let event = tokio::time::timeout(tokio::time::Duration::from_secs(5), events.next())
                .await
                .map_err(|_| {
                    SeleniumBaseError::assertion_failed("timed out waiting for a CDP network event")
                })?
                .ok_or_else(|| {
                    SeleniumBaseError::assertion_failed(
                        "CDP event stream ended without emitting an event",
                    )
                })?;
            if event.method.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "CDP event method must not be empty",
                ));
            }
            page.locator("#webdriver-result")
                .expect()
                .to_contain_text("missing")
                .await?;

            Ok(())
        })
        .await
}
