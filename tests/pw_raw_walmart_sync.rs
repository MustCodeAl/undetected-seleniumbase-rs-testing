//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_walmart_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_walmart_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.walmart.com/").await?;
            // TODO(source line 6): SeleniumBase CDP method 'get_endpoint_url' needs manual migration
            //     endpoint_url = sb.get_endpoint_url()
            let attempt: Result<()> = async {
                // TODO(source line 9): this `with` block is not translated: its body follows without the context manager
                //     with sync_playwright() as p:
                // TODO(source line 10): `p.chromium` is not translated
                //     browser = p.chromium.connect_over_cdp(endpoint_url)
                // TODO(source line 11): `browser.contexts` is not translated
                //     page = browser.contexts[0].pages[0]
                let search_box = "input[aria-label=\"Search\"]";
                let search = "Settlers of Catan Board Game";
                let required_text = "Catan";
                // TODO(source line 15): `page.wait_for_timeout()` is not translated
                //     page.wait_for_timeout(1800)
                page.locator(search_box).click().await?;
                // TODO(source line 17): `page.wait_for_timeout()` is not translated
                //     page.wait_for_timeout(1200)
                page.locator(search_box).send_keys(&format!("{}\n", search)).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(3.8)).await;
                // TODO(source line 20): SeleniumBase CDP method 'remove_elements' needs manual migration
                //     sb.remove_elements('[data-testid="skyline-ad"]')
                // TODO(source line 21): SeleniumBase CDP method 'remove_elements' needs manual migration
                //     sb.remove_elements('[data-testid="sba-container"]')
                println!("{}", format!("*** Walmart Search for \"{}\":", search));
                println!("{}", format!("    (Results must contain \"{}\".)", required_text));
                let mut unique_item: Vec<String> = Vec::new();
                let pop_up = "[data-automation-id=\"sb-btn-close-mark\"]";
                // TODO(source line 26): `page.locator()` is not translated
                //     page.locator(pop_up).count() > 0
                if false {
                    // TODO(source line 27): `page.click()` is not translated
                    //     page.click(pop_up)
                }
                // TODO(source line 28): `page.wait_for_timeout()` is not translated
                //     page.wait_for_timeout(1200)
                // TODO(source line 29): `page.wait_for_selector()` is not translated
                //     page.wait_for_selector('[data-item-id]', timeout=10000)
                // TODO(source line 30): `page.wait_for_timeout()` is not translated
                //     page.wait_for_timeout(600)
                for i in 0..10 {
                    // TODO(source line 32): SeleniumBase CDP method 'scroll_down' needs manual migration
                    //     sb.scroll_down(16)
                }
                // TODO(source line 33): `page.locator()` is not translated
                //     items = page.locator('[data-item-id]')
                // TODO(source line 34): `items.count()` is not translated
                //     for i in range(items.count()):
                Ok(())
            }.await;
            if let Err(e) = &attempt {
                println!("{}", e);
            }
            Ok(())
        })
        .await
}
