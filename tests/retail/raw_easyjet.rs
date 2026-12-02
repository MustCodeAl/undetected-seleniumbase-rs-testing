//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_easyjet`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_easyjet(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", ad_block=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.easyjet.com/en/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.8)).await;
            page.locator("button#ensRejectAds")
                .click_if_visible_with_timeout(std::time::Duration::from_secs(2))
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"from\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"from\"]")
                .type_text("London Gatwick")
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("span[data-testid=\"airport-name\"]")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"to\"]")
                .type_text("Paris")
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("span[data-testid=\"airport-name\"]")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"when\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("[data-testid=\"month\"]:last-of-type [aria-disabled=\"false\"]")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("[data-testid=\"month\"]:last-of-type [aria-disabled=\"false\"]")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button[data-testid=\"submit\"]")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(4.0)).await;
            page.bring_to_front().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            for tab in page.browser().pages().await? {
                tab.locator("button#ensCloseBanner")
                    .click_if_visible()
                    .await?;
            }
            let days = page
                .locator("div[class*=\"FlightGridLayout_column\"]")
                .all_waiting()
                .await?;
            for day in &days {
                let text = day.text().await?;
                if text.trim().is_empty() {
                    continue;
                }
                let header = text.split('\n').take(2).collect::<Vec<_>>().join(" ");
                println!("**** {header} ****");
                let fares = day.locator("button[class*=\"flightDet\"]").all().await?;
                if fares.is_empty() {
                    println!("No flights today!");
                }
                for fare in &fares {
                    println!("{}", fare.text().await?);
                }
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
