//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_nike_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_nike_sync(sb_cdp: SbCdp) -> Result<()> {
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
                //     page.goto("https://www.nike.com/")
                // TODO(source line 12): `page.click()` is not translated
                //     page.click('[data-testid="user-tools-container"] search')
                let search = "Pegasus";
                // TODO(source line 14): `page.fill()` is not translated
                //     page.fill('input[type="search"]', search)
                tokio::time::sleep(std::time::Duration::from_secs_f64(4.0)).await;
                let details = "ul[data-testid*=\"products\"] figure .details";
                // TODO(source line 17): `page.locator()` is not translated
                //     items = page.locator(details)
                // TODO(source line 18): 'items' is not defined because its assignment was not converted
                //     items
                if false {
                    println!("{}", format!("**** Found results for \"{}\": ****", search));
                }
                // TODO(source line 20): `items.count()` is not translated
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
