//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_nordstrom`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_nordstrom(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en"): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.nordstrom.com/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.2)).await;
            page.locator("input#keyword-search-input").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.8)).await;
            let search = "cocktail dresses for women teal";
            page.locator("input#keyword-search-input")
                .send_keys(&format!("{}\n", search))
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.2)).await;
            for _step in 0..17 {
                page.scroll(Scroll::By(16.0)).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.14)).await;
            }
            println!("{}", format!("*** Nordstrom Search for \"{}\":", search));
            let mut unique_item_text: Vec<String> = Vec::new();
            let items = page.locator("article").all_waiting().await?;
            for item in &items {
                let Ok(description_text) = item.locator("article h3").text().await else {
                    continue;
                };
                if description_text.is_empty() || unique_item_text.contains(&description_text) {
                    continue;
                }
                unique_item_text.push(description_text.clone());
                let price_text = item
                    .locator("div div span[aria-hidden=\"true\"]")
                    .text()
                    .await
                    .unwrap_or_default();
                println!("* {description_text} ({price_text})");
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
