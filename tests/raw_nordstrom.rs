//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_nordstrom`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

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
            page.locator("input#keyword-search-input").send_keys(&format!("{}\n", search)).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.2)).await;
            for i in 0..17 {
                // TODO(source line 13): SeleniumBase CDP method 'scroll_down' needs manual migration
                //     sb.scroll_down(16)
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.14)).await;
            }
            println!("{}", format!("*** Nordstrom Search for \"{}\":", search));
            let mut unique_item_text: Vec<String> = Vec::new();
            let items = page.locator("article").all_waiting().await?;
            for item in &items {
                // TODO(source line 19): the element method `.querySelector()` is not translated
                //     description = item.querySelector("article h3")
                // TODO(source line 20): 'description' is not defined because its assignment was not converted
                //     description and description.text not in unique_item_text
                if false {
                    // TODO(source line 21): `unique_item_text.append()` is not translated
                    //     unique_item_text.append(description.text)
                    let price_text = "";
                    // TODO(source line 23): the element method `.querySelector()` is not translated
                    //     price = item.querySelector('div div span[aria-hidden="true"]')
                    // TODO(source line 24): 'price' is not defined because its assignment was not converted
                    //     price
                    if false {
                        // TODO(source line 25): `price.text` is not translated
                        //     price_text = price.text
                        // TODO(source line 26): `description.text` is not translated
                        //     print("* %s (%s)" % (description.text, price_text))
                    }
                }
            }
            // TODO(source line 27): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
