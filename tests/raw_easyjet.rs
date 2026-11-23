//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_easyjet`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_easyjet(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", ad_block=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.easyjet.com/en/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.8)).await;
            // TODO(source line 7): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible("button#ensRejectAds", timeout=2)
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"from\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"from\"]").type_text("London Gatwick").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("span[data-testid=\"airport-name\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"to\"]").type_text("Paris").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("span[data-testid=\"airport-name\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input[name=\"when\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("[data-testid=\"month\"]:last-of-type [aria-disabled=\"false\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("[data-testid=\"month\"]:last-of-type [aria-disabled=\"false\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button[data-testid=\"submit\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(4.0)).await;
            // TODO(source line 27): SeleniumBase CDP method 'connect' needs manual migration
            //     sb.connect()
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 29): `sb.driver` has no Rust equal
            //     for window in sb.driver.window_handles:
            // TODO(source line 33): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible("button#ensCloseBanner")
            let days = page.locator("div[class*=\"FlightGridLayout_column\"]").all_waiting().await?;
            for day in &days {
                let text = day.text().await?;
                if !(!text.trim().is_empty()) {
                    continue;
                }
                // TODO(source line 38): the string method `.join()` is not translated
                //     print("**** " + " ".join(day.text.split("\n")[0:2]) + " ****")
                // TODO(source line 39): the element method `.find_elements()` is not translated
                //     fares = day.find_elements("css selector", 'button[class*="flightDet"]')
                // TODO(source line 40): 'fares' is not defined because its assignment was not converted
                //     not fares
                if false {
                    println!("No flights today!");
                }
                // TODO(source line 42): 'fares' is not defined because its assignment was not converted
                //     for fare in fares:
            }
            // TODO(source line 47): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
