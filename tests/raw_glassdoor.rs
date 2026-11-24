//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_glassdoor`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_glassdoor(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, incognito=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.glassdoor.com/Reviews/index.htm")
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.2)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
            page.locator("[data-test=\"global-nav-glassdoor-logo\"]")
                .flash()
                .await?;
            page.locator("[data-test=\"site-header-companies\"]")
                .flash()
                .await?;
            page.locator("[data-test=\"search-button\"]")
                .flash()
                .await?;
            page.locator("[data-test=\"sign-in-button\"]")
                .flash()
                .await?;
            page.locator("[data-test=\"company-search-autocomplete\"]")
                .flash()
                .await?;
            page.locator("#employer-autocomplete")
                .send_keys("NASA Goddard\n")
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
            page.locator("button[data-role-variant=\"primary\"] span:contains(\"Search\")")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            page.locator("[aria-label*=\"NASA\"] img")
                .click_if_visible()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            println!("{}", page.title().await?);
            println!("Bypassed anti-bot defenses!");
            let _pdf = page.pdf().await?;
            let _page_source = page.content().await?;
            page.screenshot().await?;
            println!("Logs have been saved to: ./latest_logs/");
            Ok(())
        })
        .await
}
