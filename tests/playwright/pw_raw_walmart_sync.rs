//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test pw_raw_walmart_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::{Scroll, State};
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_walmart_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.walmart.com/").await?;
            let search_box = "input[aria-label=\"Search\"]";
            let search = "Settlers of Catan Board Game";
            let required_text = "Catan";
            tokio::time::sleep(tokio::time::Duration::from_millis(1800)).await;
            page.locator(search_box).click().await?;
            tokio::time::sleep(tokio::time::Duration::from_millis(1200)).await;
            page.locator(search_box)
                .send_keys(&format!("{search}\n"))
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.8)).await;
            page.evaluate("document.querySelectorAll('[data-testid=\"skyline-ad\"]').forEach(el => el.remove())").await?;
            page.evaluate("document.querySelectorAll('[data-testid=\"sba-container\"]').forEach(el => el.remove())").await?;
            println!("*** Walmart Search for \"{search}\":");
            println!("    (Results must contain \"{required_text}\".)");
            let mut unique_item: Vec<String> = Vec::new();
            let pop_up = "[data-automation-id=\"sb-btn-close-mark\"]";
            let is_present = page
                .locator(pop_up)
                .count()
                .await
                .is_ok_and(|count| count > 0);
            if is_present {
                page.locator(pop_up).click().await?;
            }
            tokio::time::sleep(tokio::time::Duration::from_millis(1200)).await;
            page.with_timeout(tokio::time::Duration::from_secs(10))
                .locator("[data-item-id]")
                .wait_for(State::Visible)
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_millis(600)).await;
            for _step in 0..10 {
                page.scroll(Scroll::By(16.0)).await?;
            }
            let items = page.locator("[data-item-id]");
            let item_count = items.count().await?;
            for index in 0..item_count {
                let item = items.nth(index);
                let text = item.text().await?;
                if !text.to_lowercase().contains(&required_text.to_lowercase()) {
                    continue;
                }
                let description = item.locator("[data-automation-id=\"product-title\"]");
                if !description.is_visible().await.unwrap_or(false) {
                    continue;
                }
                let description_text = description.text().await?;
                if unique_item.contains(&description_text) {
                    continue;
                }
                unique_item.push(description_text.clone());
                println!("* {description_text}");
                let price = item.locator("[data-testid=\"unified-global-product-price\"]");
                if price.count().await? > 0 {
                    let price_text = price.text().await?;
                    let price_text = price_text.trim();
                    if !price_text.is_empty() {
                        let price_text = price_text
                            .rsplit("current price ")
                            .next()
                            .unwrap_or(price_text)
                            .replace('\n', " ");
                        println!("  ({price_text})");
                    }
                }
            }
            if unique_item.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected at least one Walmart product containing '{required_text}'"
                )));
            }
            Ok(())
        })
        .await
}
