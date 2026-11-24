//! CDP.network.ResponseReceived with CDP.network.ResourceType.XHR.

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_xhr_sb(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en"): the browser settings come from the SB_* variables and the settings file
            page.goto("about:blank").await?;
            page.execute("Network.enable", serde_json::json!({}))
                .await?;
            let (sender, mut receiver) = tokio::sync::mpsc::unbounded_channel::<String>();
            let mut network_events = page.events();
            tokio::spawn(async move {
                while let Some(event) = network_events.next().await {
                    if event.method != "Network.responseReceived" {
                        continue;
                    }
                    let resource = event
                        .params
                        .pointer("/type")
                        .and_then(|value| value.as_str())
                        .unwrap_or("");
                    if resource != "XHR" {
                        continue;
                    }
                    if let Some(url) = event
                        .params
                        .pointer("/response/url")
                        .and_then(|value| value.as_str())
                    {
                        let _ = sender.send(url.to_owned());
                    }
                }
            });
            page.goto("https://learn.microsoft.com/en-us/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            for _step in 0..10 {
                page.scroll(Scroll::By(8.0)).await?;
            }
            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            let mut xhr_responses = Vec::new();
            while let Ok(url) = receiver.try_recv() {
                xhr_responses.push(url);
            }
            for response in xhr_responses {
                println!("*** ==> XHR Request URL <== ***");
                println!("{response}");
            }
            Ok(())
        })
        .await
}
