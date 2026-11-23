//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_glassdoor`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_glassdoor(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, incognito=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.glassdoor.com/Reviews/index.htm").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.2)).await;
            // TODO(source line 7): SeleniumBase CDP method 'solve_captcha' needs manual migration
            //     sb.solve_captcha()
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
            page.locator("[data-test=\"global-nav-glassdoor-logo\"]").flash().await?;
            page.locator("[data-test=\"site-header-companies\"]").flash().await?;
            page.locator("[data-test=\"search-button\"]").flash().await?;
            page.locator("[data-test=\"sign-in-button\"]").flash().await?;
            page.locator("[data-test=\"company-search-autocomplete\"]").flash().await?;
            page.locator("#employer-autocomplete").send_keys("NASA Goddard\n").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
            page.locator("button[data-role-variant=\"primary\"] span:contains(\"Search\")").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            // TODO(source line 18): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible('[aria-label*="NASA"] img')
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            // TODO(source line 20): SeleniumBase CDP method 'get_page_title' needs manual migration
            //     print(sb.get_page_title())
            println!("Bypassed anti-bot defenses!");
            // TODO(source line 22): SeleniumBase CDP method 'save_as_pdf_to_logs' needs manual migration
            //     sb.save_as_pdf_to_logs()
            // TODO(source line 23): SeleniumBase CDP method 'save_page_source_to_logs' needs manual migration
            //     sb.save_page_source_to_logs()
            // TODO(source line 24): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            println!("Logs have been saved to: ./latest_logs/");
            Ok(())
        })
        .await
}
