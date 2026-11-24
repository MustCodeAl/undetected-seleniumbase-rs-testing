//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_nike`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_nike(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", pls="none"): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.nike.com/").await?;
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
            let details = "ul[data-testid*=\"products\"] figure .details";
            let elements = page.locator(details).all_waiting().await?;
            if !elements.is_empty() {
                println!("{}", format!("**** Found results for \"{}\": ****", search));
            }
            for element in &elements {
                let text = element.text().await?;
                println!("{}", format!("* {}", text));
            }
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
