//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_gas_info_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::sb_cdp::{Scroll};
use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_gas_info_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                // TODO(source line 6): SeleniumBase CDP method 'get_endpoint_url' needs manual migration
                //     endpoint_url = sb.get_endpoint_url()
                // TODO(source line 8): this `with` block is not translated: its body follows without the context manager
                //     with sync_playwright() as p:
                // TODO(source line 9): `p.chromium` is not translated
                //     browser = p.chromium.connect_over_cdp(endpoint_url)
                // TODO(source line 10): `browser.contexts` is not translated
                //     page = browser.contexts[0].pages[0]
                let url = "https://www.gassaferegister.co.uk/gas-safety/gas-safety-certificates-records/building-regulations-certificate/order-replacement-building-regulations-certificate/";
                // TODO(source line 16): `page.goto()` is not translated
                //     page.goto(url)
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
                // TODO(source line 18): SeleniumBase CDP method 'solve_captcha' needs manual migration
                //     sb.solve_captcha()
                // TODO(source line 19): `page.wait_for_selector()` is not translated
                //     page.wait_for_selector("#SearchTerm")
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.4)).await;
                let allow_cookies = "button:contains(\"Allow all cookies\")";
                // TODO(source line 22): SeleniumBase CDP method 'click_if_visible' needs manual migration
                //     sb.click_if_visible(allow_cookies, timeout=2)
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
                // TODO(source line 24): `page.fill()` is not translated
                //     page.fill("#SearchTerm", "Hydrogen")
                // TODO(source line 25): `page.click()` is not translated
                //     page.click("button.search-button")
                tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
                // TODO(source line 27): `page.locator()` is not translated
                //     items = page.locator("div.search-result")
                // TODO(source line 28): `items.count()` is not translated
                //     for i in range(items.count()):
                page.scroll(Scroll::Bottom).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
                Ok(())
            }.await;
            if let Err(e) = &attempt {
                println!("{}", e);
            }
            Ok(())
        })
        .await
}
