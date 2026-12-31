//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_southwest`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::Key;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_southwest(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.southwest.com/air/booking/").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.8)).await;
            let origin = "BOS";
            let destination = "MDW";
            page.locator("button#onetrust-accept-btn-handler")
                .click_if_visible()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.5)).await;
            page.locator("input#originationAirportCode").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.2)).await;
            page.locator("input#originationAirportCode").clear().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.2)).await;
            page.keyboard().type_text(origin).await?;
            page.keyboard().press(Key::Enter).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.4)).await;
            page.locator("h1").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.3)).await;
            page.locator("input#destinationAirportCode").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.2)).await;
            page.locator("input#destinationAirportCode").clear().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.2)).await;
            page.keyboard().type_text(destination).await?;
            page.keyboard().press(Key::Enter).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.4)).await;
            page.locator("h1").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.2)).await;
            page.locator("button#onetrust-accept-btn-handler")
                .click_if_visible()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.1)).await;
            page.locator("form button[data-test=\"submitField\"]")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
            page.locator("button[aria-labelledby*=\"nearby-airport-drawer-\"]")
                .click_if_visible()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(4.0)).await;
            let day = page
                .locator("[role=\"tab\"][aria-selected=\"true\"]")
                .text()
                .await?
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            println!("**** Flights from {origin} to {destination} ({day}) ****");
            let flights = page
                .locator("[class*=\"flightOptionCard__\"]")
                .all_waiting()
                .await?;
            if flights.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected at least one Southwest flight result",
                ));
            }
            let mut printed = 0_usize;
            for flight in &flights {
                let summary = flight
                    .locator("button[class*=\"fareOption__\"] span[class*=\"hiddenFromScreen__\"]")
                    .text()
                    .await?;
                let duration = flight
                    .locator("[class*=\"flightDuration__\"]")
                    .text()
                    .await?;
                let price =
                    flight.locator("[class*=\"fareOption__\"] [class*=\"visibleAmount__\"]");
                if price.count().await? == 0 {
                    continue;
                }
                let price = price.text().await?;
                printed += 1;
                println!("* {day}: {summary} ({duration}) {price}");
            }
            if printed == 0 {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected at least one priced Southwest flight card",
                ));
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
