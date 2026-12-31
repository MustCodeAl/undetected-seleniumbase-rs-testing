//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_walmart`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_walmart(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.walmart.com/").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.2)).await;
            let continue_button = "button:contains(\"Continue shopping\")";
            let is_present = page
                .locator(continue_button)
                .count()
                .await
                .is_ok_and(|c| c > 0);
            if is_present {
                page.locator(continue_button).click().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.6)).await;
            }
            page.locator("input[aria-label=\"Search\"]").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.2)).await;
            let search = "Settlers of Catan Board Game";
            let required_text = "Catan";
            page.locator("input[aria-label=\"Search\"]")
                .send_keys(&format!("{search}\n"))
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.8)).await;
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
                        && !unique_item_text.contains(&description_text)
                    {
                        unique_item_text.push(description_text.clone());
                        println!("* {description_text}");
                        let price =
                            item.locator("[data-testid=\"unified-global-product-price\"]");
                        if let Ok(text_3) = price.text().await {
                            let price_text = text_3.trim();
                            if !price_text.is_empty() {
                                let price_text = price_text
                                    .rsplit("current price ")
                                    .next()
                                    .unwrap_or(price_text);
                                println!("  ({price_text})");
                            }
                        }
                        item.scroll_into_view().await?;
                    }
                }
            }
            if unique_item_text.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected at least one Walmart product containing '{required_text}'"
                )));
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
