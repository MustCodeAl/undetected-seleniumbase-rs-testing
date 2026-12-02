//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_walmart`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_walmart(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, ad_block=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.walmart.com/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.2)).await;
            let continue_button = "button:contains(\"Continue shopping\")";
            let is_present = page
                .locator(continue_button)
                .count()
                .await
                .map(|c| c > 0)
                .unwrap_or(false);
            if is_present {
                page.locator(continue_button).click().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
            }
            page.locator("input[aria-label=\"Search\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
            let search = "Settlers of Catan Board Game";
            let required_text = "Catan";
            page.locator("input[aria-label=\"Search\"]")
                .send_keys(&format!("{search}\n"))
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.8)).await;
            page.evaluate("document.querySelectorAll('[data-testid=\"skyline-ad\"]').forEach(el => el.remove())").await?;
            page.evaluate("document.querySelectorAll('[data-testid=\"sba-container\"]').forEach(el => el.remove())").await?;
            println!("*** Walmart Search for \"{search}\":");
            println!("    (Results must contain \"{required_text}\".)");
            let mut unique_item_text: Vec<String> = Vec::new();
            page.locator("[data-automation-id=\"sb-btn-close-mark\"]")
                .click_if_visible()
                .await?;
            let items = page.locator("[data-item-id]").all_waiting().await?;
            for item in &items {
                let text = item.text().await?;
                if text.to_lowercase().contains(&required_text.to_lowercase()) {
                    let description = item.locator("[data-automation-id=\"product-title\"]");
                    let description_text = description.text().await.unwrap_or_default();
                    if !description_text.is_empty()
                        && !unique_item_text.iter().any(|seen| seen == &description_text)
                    {
                        unique_item_text.push(description_text.clone());
                        println!("* {description_text}");
                        let price =
                            item.locator("[data-testid=\"unified-global-product-price\"]");
                        if let Ok(text_3) = price.text().await {
                            let price_text = text_3.trim();
                            if !price_text.is_empty() {
                                let price_text = price_text
                                    .split("current price ")
                                    .last()
                                    .unwrap_or(price_text);
                                println!("  ({price_text})");
                            }
                        }
                        item.scroll_into_view().await?;
                    }
                }
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
