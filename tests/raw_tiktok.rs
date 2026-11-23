//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_tiktok`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_tiktok(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, guest=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.tiktok.com/@startrek?lang=en").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            // TODO(source line 7): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible('button[data-close-button="true"]')
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.3)).await;
            let text = page.locator("h2[data-e2e=\"user-bio\"]").text().await?;
            println!("{}", format!("*** {}", text));
            // TODO(source line 10): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible('button:contains("Refresh")')
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.3)).await;
            for i in 0..33 {
                // TODO(source line 13): SeleniumBase CDP method 'scroll_by_y' needs manual migration
                //     sb.scroll_by_y(33)
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.03)).await;
            }
            let items = page.locator("picture img").all_waiting().await?;
            for (i, item) in items.iter().enumerate() {
                // TODO(source line 17): the element method `.get_attribute()` is not translated
                //     print("* %s: %s" % (i, str(item.get_attribute("alt"))))
            }
            println!("{}", format!("*** {} total items found!", items.len()));
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 20): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
