//! Using CDP.network.RequestWillBeSent and CDP.network.ResponseReceived.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_res_sb(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("about:blank").await?;
            page.execute("Network.enable", serde_json::json!({}))
                .await?;
            let captured = Arc::new(AtomicUsize::new(0));
            let captured_task = Arc::clone(&captured);
            let mut network_events = page.events();
            let collector = tokio::spawn(async move {
                while let Some(event) = network_events.next().await {
                    if event.method == "Network.requestWillBeSent"
                        || event.method == "Network.responseReceived"
                    {
                        let url_matches = event
                            .params
                            .pointer("/request/url")
                            .or_else(|| event.params.pointer("/response/url"))
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(|url| url.contains("calculator"));
                        if url_matches {
                            captured_task.fetch_add(1, Ordering::Relaxed);
                        }
                        println!("{}", event.params);
                    }
                }
            });
            let url = "https://seleniumbase.io/apps/calculator";
            page.goto(url).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            collector.abort();
            if captured.load(Ordering::Relaxed) == 0 {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected at least one network event for the calculator URL",
                ));
            }
            Ok(())
        })
        .await
}
