//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test pw_raw_nike_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_nike_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                page.goto("https://www.nike.com/").await?;
                page.locator("[data-testid=\"user-tools-container\"] search")
                    .click()
                    .await?;
                let search = "Pegasus";
                page.locator("input[type=\"search\"]").fill(search).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(4.0)).await;
                let details = "ul[data-testid*=\"products\"] figure .details";
                let items = page.locator(details).all_waiting().await?;
                if items.is_empty() {
                    return Err(SeleniumBaseError::assertion_failed(format!(
                        "expected at least one Nike product result for '{search}'"
                    )));
                }
                println!("**** Found results for \"{search}\": ****");
                for item in &items {
                    let text = item.text().await?;
                    println!("* {text}");
                }
                Ok(())
            }
            .await;
            attempt
        })
        .await
}
