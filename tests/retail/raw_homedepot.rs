//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_homedepot`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::State;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_homedepot(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.homedepot.com/").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.5)).await;
            page.locator("[data-testid=\"CloseIcon\"]")
                .click_if_visible_with_timeout(tokio::time::Duration::from_secs(3))
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.2)).await;
            let search_box = "input#typeahead-search-field-input";
            let search = "Computer Chair";
            let category = "Gaming Chairs";
            let required_text = "Chair";
            page.locator(search_box).click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.8)).await;
            page.locator(search_box).send_keys(search).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.6)).await;
            page.locator("button#typeahead-search-icon-button")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.8)).await;
            page.locator(format!("a[aria-label=\"{category}\"]"))
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.8)).await;
            println!("*** Home Depot Search for \"{search}\":");
            println!("    (Results must contain \"{required_text}\".)");
            let mut unique_item_text: Vec<String> = Vec::new();
            let product_pod = "div[data-testid=\"product-pod\"]";
            page.locator(product_pod).wait_for(State::Visible).await?;
            let items = page.locator(product_pod).all().await?;
            for item in &items {
                let text = item.text().await?;
                if text.contains(required_text) && !unique_item_text.contains(&text) {
                    unique_item_text.push(text.clone());
                    println!("* {text}");
                }
            }
            if unique_item_text.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected at least one Home Depot product containing '{required_text}'"
                )));
            }
            Ok(())
        })
        .await
}
