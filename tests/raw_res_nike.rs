//! Using CDP.network.RequestWillBeSent and CDP.network.ResponseReceived.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_res_nike(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", pls="none"): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.nike.com/").await?;
            page.execute("Network.enable", serde_json::json!({}))
                .await?;
            let mut network_events = page.events();
            tokio::spawn(async move {
                while let Some(event) = network_events.next().await {
                    if event.method == "Network.requestWillBeSent" {
                        if let Some(url) = event
                            .params
                            .pointer("/request/url")
                            .and_then(|value| value.as_str())
                        {
                            println!("*** ==> RequestWillBeSent <== ***\n{url}");
                        }
                    } else if event.method == "Network.responseReceived" {
                        println!("*** ==> ResponseReceived <== ***\n{}", event.params);
                    }
                }
            });
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            page.locator("[data-testid=\"user-tools-container\"] search")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
            let search = "Nike Air Force 1";
            page.locator("input[type=\"search\"]")
                .send_keys(search)
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(4.0)).await;
            let elements = page
                .locator("ul[data-testid*=\"products\"] figure .details")
                .all_waiting()
                .await?;
            if !elements.is_empty() {
                println!("**** Found results for \"{search}\": ****");
            }
            for element in &elements {
                let text = element.text().await?;
                println!("* {text}");
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
