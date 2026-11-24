//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_walmart`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_walmart(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, ad_block=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.walmart.com/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.2)).await;
            let continue_button = "button:contains(\"Continue shopping\")";
            // TODO(source line 8): SeleniumBase CDP method 'is_element_visible' needs manual migration
            //     sb.is_element_visible(continue_button)
            if false {
                // TODO(source line 9): SeleniumBase CDP method 'gui_click_element' needs manual migration
                //     sb.gui_click_element(continue_button)
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
            }
            page.locator("input[aria-label=\"Search\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
            let search = "Settlers of Catan Board Game";
            let required_text = "Catan";
            page.locator("input[aria-label=\"Search\"]").send_keys(&format!("{}\n", search)).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.8)).await;
            // TODO(source line 17): SeleniumBase CDP method 'remove_elements' needs manual migration
            //     sb.remove_elements('[data-testid="skyline-ad"]')
            // TODO(source line 18): SeleniumBase CDP method 'remove_elements' needs manual migration
            //     sb.remove_elements('[data-testid="sba-container"]')
            println!("{}", format!("*** Walmart Search for \"{}\":", search));
            println!("{}", format!("    (Results must contain \"{}\".)", required_text));
            let mut unique_item_text: Vec<String> = Vec::new();
            // TODO(source line 22): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible('[data-automation-id="sb-btn-close-mark"]')
            let items = page.locator("[data-item-id]").all_waiting().await?;
            for item in &items {
                let text = item.text().await?;
                if text.to_lowercase().contains(&required_text.to_lowercase()) {
                    let description = item.locator("[data-automation-id=\"product-title\"]");
                    // TODO(source line 29): this value cannot be used as a condition
                    //     description and description.text not in unique_item_text
                    if false {
                        // TODO(source line 30): `unique_item_text.append()` is not translated
                        //     unique_item_text.append(description.text)
                        let text_2 = description.text().await?;
                        println!("{}", format!("* {}", text_2));
                        let price = item.locator("[data-testid=\"unified-global-product-price\"]");
                        // TODO(source line 35): this value cannot be used as a condition
                        //     price and price.text.strip()
                        if false {
                            let text_3 = price.text().await?;
                            let price_text = text_3.trim();
                            // TODO(source line 37): the string method `.split()` is not translated
                            //     price_text = price_text.split("current price ")[-1]
                            println!("{}", format!("  ({})", price_text));
                        }
                        // TODO(source line 39): the element method `.scroll_into_view()` is not translated
                        //     item.scroll_into_view()
                    }
                }
            }
            // TODO(source line 40): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
