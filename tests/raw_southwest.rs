//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_southwest`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::sb_cdp::Key;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_southwest(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", ad_block=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.southwest.com/air/booking/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.8)).await;
            let origin = "BOS";
            let destination = "MDW";
            page.locator("button#onetrust-accept-btn-handler")
                .click_if_visible()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
            page.locator("input#originationAirportCode").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            page.locator("input#originationAirportCode").clear().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            page.keyboard().press(Key::Space).await?;
            page.keyboard().press(Key::Enter).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
            page.locator("input#originationAirportCode").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.4)).await;
            page.keyboard().type_text(origin).await?;
            page.keyboard().press(Key::Enter).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.4)).await;
            page.locator("h1").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.3)).await;
            page.locator("input#destinationAirportCode").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            page.locator("input#destinationAirportCode").clear().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            page.keyboard().type_text(destination).await?;
            page.keyboard().press(Key::Enter).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.4)).await;
            page.locator("h1").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            page.locator("button#onetrust-accept-btn-handler")
                .click_if_visible()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.1)).await;
            page.locator("form button[data-test=\"submitField\"]")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            page.locator("button[aria-labelledby*=\"nearby-airport-drawer-\"]")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(4.0)).await;
            let day = page
                .locator("[aria-current=\"true\"] span[class*=\"cal\"]")
                .text()
                .await?;
            println!(
                "{}",
                format!("**** Flights from {} to {} ****", origin, destination)
            );
            let flights = page
                .locator("li.air-booking-select-detail")
                .all_waiting()
                .await?;
            for flight in &flights {
                let text = flight.text().await?;
                let departs = text.split("Departs").last().unwrap_or("").trim().to_owned();
                let departs = format!("{}M", departs.split('M').next().unwrap_or("").trim());
                let arrives = text.split("Arrives").last().unwrap_or("").trim().to_owned();
                let arrives = format!("{}M", arrives.split('M').next().unwrap_or("").trim());
                let stops = flight.locator(".flight-stops-badge").text().await?;
                let duration = flight
                    .locator("[class*=\"flight-duration\"]")
                    .text()
                    .await?;
                let price = flight.locator("span.currency span[aria-hidden]");
                if price.count().await? == 0 {
                    continue;
                }
                let price = price.text().await?;
                println!("* {day}, {departs} -> {arrives} ({stops}: {duration}) {price}");
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
