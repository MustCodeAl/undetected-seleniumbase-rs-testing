//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_nike`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_nike(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.nike.com/").await?;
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
            let details = "ul[data-testid*=\"products\"] figure .details";
            let elements = page.locator(details).all_waiting().await?;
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
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
