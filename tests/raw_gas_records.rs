//! (Bypasses the Imperva/Incapsula hCaptcha)

use seleniumbase_rs::sb_cdp::{Scroll, State};
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_gas_records(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
            let url = "https://www.gassaferegister.co.uk/gas-safety/gas-safety-certificates-records/building-regulations-certificate/order-replacement-building-regulations-certificate/";
            page.goto(url).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
            page.solve_captcha().await?;
            page.locator("#SearchTerm").wait_for(State::Visible).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.4)).await;
            let allow_cookies = "button:contains(\"Allow all cookies\")";
            page.locator(allow_cookies)
                .click_if_visible_with_timeout(std::time::Duration::from_secs(3))
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("#SearchTerm").send_keys("Hydrogen").await?;
            page.locator(allow_cookies)
                .click_if_visible_with_timeout(std::time::Duration::from_secs(1))
                .await?;
            page.locator("button.search-button").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            let results = page.locator("div.search-result").all_waiting().await?;
            for result in &results {
                let text = result.text().await?;
                let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
                println!("{text}\n");
            }
            page.scroll(Scroll::Bottom).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
