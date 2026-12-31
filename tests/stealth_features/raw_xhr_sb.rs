//! CDP.network.ResponseReceived with CDP.network.ResourceType.XHR.

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_xhr_sb(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("about:blank").await?;
            page.execute("Network.enable", serde_json::json!({}))
                .await?;
            let (sender, mut receiver) = tokio::sync::mpsc::channel::<String>(256);
            let mut network_events = page.events();
            let collector = tokio::spawn(async move {
                while let Some(event) = network_events.next().await {
                    if event.method != "Network.responseReceived" {
                        continue;
                    }
                    let resource = event
                        .params
                        .pointer("/type")
                        .and_then(|value| value.as_str())
                        .unwrap_or("");
                    if resource != "XHR" && resource != "Fetch" {
                        continue;
                    }
                    if let Some(url) = event
                        .params
                        .pointer("/response/url")
                        .and_then(|value| value.as_str())
                    {
                        let _ = sender.try_send(url.to_owned());
                    }
                }
            });
            page.goto("https://learn.microsoft.com/en-us/").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            for _step in 0..10 {
                page.scroll(Scroll::By(8.0)).await?;
            }
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
            collector.abort();
            let mut xhr_responses = Vec::new();
            while let Ok(url) = receiver.try_recv() {
                xhr_responses.push(url);
            }
            if xhr_responses.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected at least one XHR or Fetch response from learn.microsoft.com",
                ));
            }
            for response in xhr_responses {
                println!("*** ==> XHR Request URL <== ***");
                println!("{response}");
            }
            Ok(())
        })
        .await
}
