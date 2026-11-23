//! (Bypasses the Imperva/Incapsula hCaptcha)

use seleniumbase_rs::sb_cdp::{Scroll, State};
use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_gas_records(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
            let url = "https://www.gassaferegister.co.uk/gas-safety/gas-safety-certificates-records/building-regulations-certificate/order-replacement-building-regulations-certificate/";
            page.goto(url).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
            // TODO(source line 12): SeleniumBase CDP method 'solve_captcha' needs manual migration
            //     sb.solve_captcha()
            page.locator("#SearchTerm").wait_for(State::Visible).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.4)).await;
            let allow_cookies = "button:contains(\"Allow all cookies\")";
            // TODO(source line 16): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible(allow_cookies, timeout=3)
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("#SearchTerm").send_keys("Hydrogen").await?;
            // TODO(source line 19): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible(allow_cookies, timeout=1)
            page.locator("button.search-button").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            let results = page.locator("div.search-result").all_waiting().await?;
            for result in &results {
                let text = result.text().await?;
                // TODO(source line 24): arithmetic on values that are not numbers
                //     print(result.text.replace(" " * 12, " ").strip() + "\n")
            }
            page.scroll(Scroll::Bottom).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 27): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
