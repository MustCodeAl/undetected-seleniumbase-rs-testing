//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_footlocker`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_footlocker(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", ad_block=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.footlocker.com/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            // TODO(source line 7): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible('button[id*="Agree"]')
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
            page.locator("input[name=\"query\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
            let search = "Nike Shoes";
            page.locator("input[name=\"query\"]").send_keys(search).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            page.locator("ul[id*=\"typeahead\"] li div").click().await?;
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
            // TODO(source line 23): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
