//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test pw_raw_gas_info_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::{Scroll, State};
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_gas_info_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                let url = "https://www.gassaferegister.co.uk/gas-safety/gas-safety-certificates-records/building-regulations-certificate/order-replacement-building-regulations-certificate/";
                page.goto(url).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
                page.solve_captcha().await?;
                page.locator("#SearchTerm").wait_for(State::Visible).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.4)).await;
                let allow_cookies = "button:contains(\"Allow all cookies\")";
                page.locator(allow_cookies).click_if_visible().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
                page.locator("#SearchTerm").fill("Hydrogen").await?;
                page.locator("button.search-button").click().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
                let results = page.locator("div.search-result").all_waiting().await?;
                if results.is_empty() {
                    return Err(SeleniumBaseError::assertion_failed(
                        "expected at least one Gas Safe Register search result",
                    ));
                }
                for result in &results {
                    let text = result.text().await?;
                    println!("{text}");
                }
                page.scroll(Scroll::Bottom).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
                Ok(())
            }
            .await;
            attempt
        })
        .await
}
