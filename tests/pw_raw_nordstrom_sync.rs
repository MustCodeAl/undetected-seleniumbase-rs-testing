//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_nordstrom_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_nordstrom_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                page.goto("https://www.nordstrom.com/").await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
                page.locator("input#keyword-search-input").click().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.8)).await;
                let search = "cocktail dresses for women teal";
                page.locator("input#keyword-search-input")
                    .send_keys(&format!("{}\n", search))
                    .await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.2)).await;
                for _i in 0..17 {
                    page.scroll(Scroll::By(16.0)).await?;
                    tokio::time::sleep(std::time::Duration::from_secs_f64(0.14)).await;
                }
                println!("{}", format!("*** Nordstrom Search for \"{}\":", search));
                let mut unique_item_text: Vec<String> = Vec::new();
                let items = page.locator("article").all_waiting().await?;
                for item in &items {
                    if let Ok(description_elem) = item.locator("article h3").all().await {
                        if let Some(desc) = description_elem.first() {
                            if let Ok(desc_text) = desc.text().await {
                                if !unique_item_text.contains(&desc_text) {
                                    unique_item_text.push(desc_text.clone());
                                    let mut price_text = String::new();
                                    if let Ok(price_elem) = item
                                        .locator("div div span[aria-hidden=\"true\"]")
                                        .all()
                                        .await
                                    {
                                        if let Some(price) = price_elem.first() {
                                            if let Ok(p_text) = price.text().await {
                                                price_text = p_text;
                                            }
                                        }
                                    }
                                    println!("* {} ({})", desc_text, price_text);
                                }
                            }
                        }
                    }
                }
                Ok(())
            }
            .await;
            if let Err(e) = &attempt {
                println!("{}", e);
            }
            Ok(())
        })
        .await
}
