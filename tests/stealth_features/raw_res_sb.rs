//! Using CDP.network.RequestWillBeSent and CDP.network.ResponseReceived.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_res_sb(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("about:blank").await?;
            page.execute("Network.enable", serde_json::json!({}))
                .await?;
            let mut network_events = page.events();
            tokio::spawn(async move {
                while let Some(event) = network_events.next().await {
                    if event.method == "Network.requestWillBeSent"
                        || event.method == "Network.responseReceived"
                    {
                        println!("{}", event.params);
                    }
                }
            });
            let url = "https://seleniumbase.io/apps/calculator";
            page.goto(url).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}
