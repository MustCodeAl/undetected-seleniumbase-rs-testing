//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_albertsons`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_albertsons(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en"): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.albertsons.com/recipes/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            // TODO(source line 7): SeleniumBase CDP method 'remove_element' needs manual migration
            //     sb.remove_element("div > div > article")
            // TODO(source line 8): SeleniumBase CDP method 'scroll_into_view' needs manual migration
            //     sb.scroll_into_view('input[type="search"]')
            let close_btn = ".notification-alert-wrapper__close-button";
            // TODO(source line 10): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible(close_btn)
            page.locator("input#search-suggestion-input").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            let search = "Avocado Smoked Salmon";
            let required_text = "Salmon";
            page.locator("input#search-suggestion-input").send_keys(search).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.8)).await;
            page.locator("#suggestion-0 a span").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.8)).await;
            // TODO(source line 19): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible(close_btn)
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.2)).await;
            println!("{}", format!("*** Albertsons Search for \"{}\":", search));
            println!("{}", format!("    (Results must contain \"{}\".)", required_text));
            let mut unique_item_text: Vec<String> = Vec::new();
            let item_selector = "a[href*=\"/meal-plans-recipes/shop/\"]";
            let items = page.locator(item_selector).all_waiting().await?;
            for item in &items {
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.06)).await;
                let text = item.text().await?;
                if text.contains(required_text) {
                    // TODO(source line 29): `.flash()` with keyword arguments is not translated
                    //     item.flash(color="44CC88")
                    tokio::time::sleep(std::time::Duration::from_secs_f64(0.025)).await;
                    let text_2 = item.text().await?;
                    // TODO(source line 31): `in` is translated on a string or a list of strings
                    //     item.text not in unique_item_text
                    if false {
                        // TODO(source line 32): `unique_item_text.append()` is not translated
                        //     unique_item_text.append(item.text)
                        let text_3 = item.text().await?;
                        println!("{}", format!("* {}", text_3));
                    }
                }
            }
            // TODO(source line 34): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
