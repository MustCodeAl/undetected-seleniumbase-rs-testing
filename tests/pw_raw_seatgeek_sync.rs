//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_seatgeek_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_seatgeek_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://seatgeek.com/").await?;
            // TODO(source line 6): SeleniumBase CDP method 'get_endpoint_url' needs manual migration
            //     endpoint_url = sb.get_endpoint_url()
            let attempt: Result<()> = async {
                // TODO(source line 9): this `with` block is not translated: its body follows without the context manager
                //     with sync_playwright() as p:
                // TODO(source line 10): `p.chromium` is not translated
                //     browser = p.chromium.connect_over_cdp(endpoint_url)
                // TODO(source line 11): `browser.contexts` is not translated
                //     page = browser.contexts[0].pages[0]
                let input_field = "input[name=\"search\"]";
                // TODO(source line 13): `page.wait_for_selector()` is not translated
                //     page.wait_for_selector(input_field)
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.6)).await;
                let query = "Jerry Seinfeld";
                page.locator(input_field).send_keys(query).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.6)).await;
                // TODO(source line 18): `page.click()` is not translated
                //     page.click("li#active-result-item")
                tokio::time::sleep(std::time::Duration::from_secs_f64(4.2)).await;
                println!("{}", format!("*** SeatGeek Search for \"{}\":", query));
                // TODO(source line 21): `page.locator()` is not translated
                //     items = page.locator('[data-testid="listing-item"]')
                // TODO(source line 22): `items.count()` is not translated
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
