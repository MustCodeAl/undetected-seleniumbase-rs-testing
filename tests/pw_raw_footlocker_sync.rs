//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_footlocker_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_footlocker_sync(sb_cdp: SbCdp) -> Result<()> {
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
                //     page.goto("https://www.footlocker.com/")
                let input_field = "input[name=\"query\"]";
                // TODO(source line 13): `page.wait_for_selector()` is not translated
                //     page.wait_for_selector(input_field)
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
                // TODO(source line 15): SeleniumBase CDP method 'click_if_visible' needs manual migration
                //     sb.click_if_visible('button[id*="Agree"]')
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
                // TODO(source line 17): `page.click()` is not translated
                //     page.click(input_field)
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
                let search = "Nike Shoes";
                page.locator(input_field).send_keys(search).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
                // TODO(source line 22): `page.click()` is not translated
                //     page.click('ul[id*="typeahead"] li div')
                tokio::time::sleep(std::time::Duration::from_secs_f64(3.5)).await;
                let elements = page.locator("a.ProductCard-link").all_waiting().await?;
                if !elements.is_empty() {
                    println!("{}", format!("**** Found results for \"{}\": ****", search));
                }
                for element in &elements {
                    println!("------------------ >>>");
                    let text = element.text().await?;
                    println!("{}", format!("* {}", text));
                }
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
                Ok(())
            }.await;
            if let Err(e) = &attempt {
                println!("{}", e);
            }
            Ok(())
        })
        .await
}
