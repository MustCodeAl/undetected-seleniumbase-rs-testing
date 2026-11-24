//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_nordstrom_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_nordstrom_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // TODO(source line 5): SeleniumBase CDP method 'get_endpoint_url' needs manual migration
            //     endpoint_url = sb.get_endpoint_url()
            let attempt: Result<()> = async {
                // TODO(source line 8): this `with` block is not translated: its body follows without the context manager
                //     with sync_playwright() as p:
                // TODO(source line 9): `p.chromium` is not translated
                //     browser = p.chromium.connect_over_cdp(endpoint_url)
                // TODO(source line 10): `browser.contexts` is not translated
                //     page = browser.contexts[0].pages[0]
                // TODO(source line 11): `page.goto()` is not translated
                //     page.goto("https://www.nordstrom.com/")
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
                // TODO(source line 13): `page.click()` is not translated
                //     page.click("input#keyword-search-input")
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.8)).await;
                let search = "cocktail dresses for women teal";
                page.locator("input#keyword-search-input").send_keys(&format!("{}\n", search)).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.2)).await;
                for i in 0..17 {
                    // TODO(source line 19): SeleniumBase CDP method 'scroll_down' needs manual migration
                    //     sb.scroll_down(16)
                    tokio::time::sleep(std::time::Duration::from_secs_f64(0.14)).await;
                }
                println!("{}", format!("*** Nordstrom Search for \"{}\":", search));
                let mut unique_item_text: Vec<String> = Vec::new();
                let items = page.locator("article").all_waiting().await?;
                for item in &items {
                    // TODO(source line 25): the element method `.querySelector()` is not translated
                    //     description = item.querySelector("article h3")
                    // TODO(source line 26): 'description' is not defined because its assignment was not converted
                    //     description and description.text not in unique_item_text
                    if false {
                        // TODO(source line 27): `unique_item_text.append()` is not translated
                        //     unique_item_text.append(description.text)
                        let price_text = "";
                        // TODO(source line 29): the element method `.querySelector()` is not translated
                        //     price = item.querySelector('div div span[aria-hidden="true"]')
                        // TODO(source line 30): 'price' is not defined because its assignment was not converted
                        //     price
                        if false {
                            // TODO(source line 31): `price.text` is not translated
                            //     price_text = price.text
                            // TODO(source line 32): `description.text` is not translated
                            //     print("* %s (%s)" % (description.text, price_text))
                        }
                    }
                }
                Ok(())
            }.await;
            if let Err(e) = &attempt {
                println!("{}", e);
            }
            Ok(())
        })
        .await
}
