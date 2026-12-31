//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_glassdoor`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_glassdoor(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.glassdoor.com/Reviews/index.htm")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.2)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.6)).await;
            page.locator("[data-test=\"global-nav-glassdoor-logo\"]")
                .flash()
                .await?;
            page.locator("[data-test=\"site-header-research-companies\"]")
                .flash()
                .await?;
            page.locator("[data-test=\"search-button\"]")
                .flash()
                .await?;
            page.locator("[data-test=\"sign-in-button\"]")
                .flash()
                .await?;
            let employer_input = "[data-test=\"company-index-search-employer-input\"]";
            page.locator(employer_input).flash().await?;
            page.locator(employer_input)
                .send_keys("NASA Goddard\n")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("[role=\"option\"]").click_if_visible().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            page.locator("[aria-label*=\"NASA\"] img")
                .click_if_visible()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            let title = page.title().await?;
            if title.trim().is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected non-empty Glassdoor page title",
                ));
            }
            println!("{title}");
            println!("Bypassed anti-bot defenses!");
            let _pdf = page.pdf().await?;
            let _page_source = page.content().await?;
            page.screenshot().await?;
            println!("Logs have been saved to: ./latest_logs/");
            Ok(())
        })
        .await
}
