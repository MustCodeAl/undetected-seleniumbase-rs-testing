//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_hyatt`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_hyatt(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", guest=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.hyatt.com/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.6)).await;
            page.locator("button[aria-label=\"Close\"]")
                .click_if_visible()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.1)).await;
            page.locator("#onetrust-reject-all-handler")
                .click_if_visible()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
            let location = "Anaheim, CA, USA";
            page.locator("input[id=\"search-term\"]")
                .type_text(location)
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
            page.locator("li[data-js=\"suggestion\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
            page.locator("button[aria-label=\"Close\"]")
                .click_if_visible()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.8)).await;
            page.locator("button.be-button-shop").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("[label=\"Find Hotels\"]")
                .click_if_visible()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(5.5)).await;
            let card_info = "div[data-booking-status=\"BOOKABLE\"] [class*=\"HotelCard_info\"]";
            let hotels = page.locator(card_info).all_waiting().await?;
            println!("{}", format!("Hyatt Hotels in {}:", location));
            let text = page
                .locator("span[class*=\"summary_destination\"]")
                .text()
                .await?;
            println!("{}", format!("({})", text));
            if hotels.len() == 0 {
                println!("No availability over the selected dates!");
            }
            for hotel in &hotels {
                let text_2 = hotel.text().await?;
                let info = text_2.trim();
                if info.contains("Avg/Night") && !info.starts_with("Rates from") {
                    let name = info.split(" (").next().unwrap_or(info).to_owned();
                    let name = name.split(" + ").next().unwrap_or(&name).to_owned();
                    let name = name.split(" Award Cat").next().unwrap_or(&name).to_owned();
                    let name = name
                        .split(" Rates from :")
                        .next()
                        .unwrap_or(&name)
                        .to_owned();
                    let price = info
                        .split("Rates from : ")
                        .nth(1)
                        .and_then(|rest| rest.split(" Avg/Night").next())
                        .unwrap_or("?");
                    println!("* {name} => {price}");
                }
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
