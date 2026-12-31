//! Using CDP.network.RequestWillBeSent and CDP.network.ResponseReceived.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_res_nike(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.nike.com/").await?;
            page.execute("Network.enable", serde_json::json!({}))
                .await?;
            let captured = Arc::new(AtomicUsize::new(0));
            let captured_task = Arc::clone(&captured);
            let mut network_events = page.events();
            let collector = tokio::spawn(async move {
                while let Some(event) = network_events.next().await {
                    if event.method == "Network.requestWillBeSent" {
                        captured_task.fetch_add(1, Ordering::Relaxed);
                        if let Some(url) = event
                            .params
                            .pointer("/request/url")
                            .and_then(|value| value.as_str())
                        {
                            println!("*** ==> RequestWillBeSent <== ***\n{url}");
                        }
                    } else if event.method == "Network.responseReceived" {
                        captured_task.fetch_add(1, Ordering::Relaxed);
                        println!("*** ==> ResponseReceived <== ***\n{}", event.params);
                    }
                }
            });
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
            page.locator("[data-testid=\"user-tools-container\"] search")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.5)).await;
            let search = "Nike Air Force 1";
            page.locator("input[type=\"search\"]")
                .send_keys(search)
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(4.0)).await;
            let elements = page
                .locator("ul[data-testid*=\"products\"] figure .details")
                .all_waiting()
                .await?;
            collector.abort();
            if captured.load(Ordering::Relaxed) == 0 {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected at least one Nike network event",
                ));
            }
            if elements.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected at least one Nike product result for '{search}'"
                )));
            }
            println!("**** Found results for \"{search}\": ****");
            for element in &elements {
                let text = element.text().await?;
                println!("* {text}");
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
