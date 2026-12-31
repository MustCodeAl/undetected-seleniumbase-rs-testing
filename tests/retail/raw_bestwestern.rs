//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_bestwestern`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_bestwestern(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.bestwestern.com/en_US.html").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            page.locator(".onetrust-close-btn-handler")
                .click_if_visible()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input#destination-input").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            let location = "Palm Springs, CA, USA";
            page.locator("input#destination-input")
                .send_keys(location)
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("ul#google-suggestions li").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button#btn-modify-stay-update")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(4.0)).await;
            page.locator("label#available-label").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
            println!("Best Western Hotels in {location}:");
            let summary_details = page.locator("#summary-details-column").text().await?;
            let dates = summary_details
                .rsplit("DESTINATION")
                .next()
                .unwrap_or_default()
                .split(" CHECK-OUT")
                .next()
                .unwrap_or_default()
                .trim();
            let dates = format!("{dates} CHECK-OUT").replace("  ", " ");
            println!("(Dates: {dates})");
            let flip_cards = page.locator(".flipCard").all_waiting().await?;
            if flip_cards.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected at least one Best Western hotel card for '{location}'"
                )));
            }
            for (i, flip_card) in flip_cards.iter().enumerate() {
                let hotel = flip_card.locator(".hotelName");
                let price = flip_card.locator(".priceSection");
                let Ok(text) = hotel.text().await else {
                    continue;
                };
                let Ok(text_2) = price.text().await else {
                    continue;
                };
                println!("* {}: {} => {}", i + 1, text.trim(), text_2.trim());
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
