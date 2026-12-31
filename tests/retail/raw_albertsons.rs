//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_albertsons`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_albertsons(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.albertsons.com/recipes/").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
            page.evaluate(
                "document.querySelectorAll('div > div > article').forEach(el => el.remove())",
            )
            .await?;
            page.locator("input[type=\"search\"]")
                .scroll_into_view()
                .await?;
            let close_btn = ".notification-alert-wrapper__close-button";
            page.locator(close_btn).click_if_visible().await?;
            page.locator("input#search-suggestion-input")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.2)).await;
            let search = "Avocado Smoked Salmon";
            let required_text = "Salmon";
            page.locator("input#search-suggestion-input")
                .send_keys(search)
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.8)).await;
            page.locator("#suggestion-0 a span").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.8)).await;
            page.locator(close_btn).click_if_visible().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.2)).await;
            println!("*** Albertsons Search for \"{search}\":");
            println!("    (Results must contain \"{required_text}\".)");
            let mut unique_item_text: Vec<String> = Vec::new();
            let item_selector = "a[href*=\"/meal-plans-recipes/shop/\"]";
            let items = page.locator(item_selector).all_waiting().await?;
            for item in &items {
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.06)).await;
                let text = item.text().await?;
                if text.contains(required_text) {
                    item.flash().await?;
                    tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.025)).await;
                    let text_3 = item.text().await?;
                    if !unique_item_text.iter().any(|seen| seen == &text_3) {
                        unique_item_text.push(text_3.clone());
                        println!("* {text_3}");
                    }
                }
            }
            if unique_item_text.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected at least one Albertsons recipe containing '{required_text}'"
                )));
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
