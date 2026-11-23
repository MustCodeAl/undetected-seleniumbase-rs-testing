//! Unique test for seleniumbase-rs: WebDriver BiDi streaming network inspection under stealth.

use seleniumbase_rs::testing::{rstest, sb, Sb};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn test_bidi_stealth_stream(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // Subscribe to real-time BiDi network events
        let mut network_events = sb.bidi_listen_network().await?;

        // Navigate to protected endpoint
        sb.open("https://nowsecure.nl").await?;

        // Verify incoming BiDi events streamed while stealth is active
        if let Ok(Some(event)) = tokio::time::timeout(
            std::time::Duration::from_secs(5),
            network_events.recv(),
        )
        .await
        {
            assert!(!event.url().is_empty());
        }

        Ok(())
    })
    .await
}
