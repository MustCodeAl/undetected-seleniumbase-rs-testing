//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_easyjet`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_easyjet(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.easyjet.com/en/").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.8)).await;
            page.locator("button#ensRejectAds")
                .click_if_visible_with_timeout(tokio::time::Duration::from_secs(2))
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"from\"]").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"from\"]")
                .type_text("London Gatwick")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("span[data-testid=\"airport-name\"]")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"to\"]")
                .type_text("Paris")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("span[data-testid=\"airport-name\"]")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"when\"]").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("[data-testid=\"month\"]:last-of-type [aria-disabled=\"false\"]")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("[data-testid=\"month\"]:last-of-type [aria-disabled=\"false\"]")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button[data-testid=\"submit\"]")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(4.0)).await;
            page.bring_to_front().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            for tab in page.browser().pages().await? {
                tab.locator("button#ensCloseBanner")
                    .click_if_visible()
                    .await?;
            }
            let days = page
                .locator("div[class*=\"FlightGridLayout_column\"]")
                .all_waiting()
                .await?;
            let mut rendered_days = 0_usize;
            for day in &days {
                let text = day.text().await?;
                if text.trim().is_empty() {
                    continue;
                }
                rendered_days += 1;
                let header = text.split('\n').take(2).collect::<Vec<_>>().join(" ");
                println!("**** {header} ****");
                let fares = day.locator("button[class*=\"flightDet\"]").all().await?;
                if fares.is_empty() {
                    println!("No flights today!");
                }
                for fare in &fares {
                    println!("{}", fare.text().await?);
                }
            }
            if rendered_days == 0 {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected at least one non-empty EasyJet flight day column",
                ));
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
