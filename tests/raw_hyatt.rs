//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_hyatt`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_hyatt(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", guest=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.hyatt.com/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.6)).await;
            // TODO(source line 7): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible('button[aria-label="Close"]')
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.1)).await;
            // TODO(source line 9): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible("#onetrust-reject-all-handler")
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
            let location = "Anaheim, CA, USA";
            page.locator("input[id=\"search-term\"]").type_text(location).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
            page.locator("li[data-js=\"suggestion\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
            // TODO(source line 16): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible('button[aria-label="Close"]')
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.8)).await;
            page.locator("button.be-button-shop").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 20): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible('[label="Find Hotels"]')
            tokio::time::sleep(std::time::Duration::from_secs_f64(5.5)).await;
            let card_info = "div[data-booking-status=\"BOOKABLE\"] [class*=\"HotelCard_info\"]";
            let hotels = page.locator(card_info).all_waiting().await?;
            println!("{}", format!("Hyatt Hotels in {}:", location));
            let text = page.locator("span[class*=\"summary_destination\"]").text().await?;
            println!("{}", format!("({})", text));
            if hotels.len() == 0 {
                println!("No availability over the selected dates!");
            }
            for hotel in &hotels {
                let text_2 = hotel.text().await?;
                let info = text_2.trim();
                if info.contains("Avg/Night") && !info.starts_with("Rates from") {
                    // TODO(source line 31): the string method `.split()` is not translated
                    //     name = info.split(" (")[0].split(" + ")[0].split(" Award Cat")[0]
                    // TODO(source line 32): `name.split()` is not translated
                    //     name = name.split(" Rates from :")[0]
                    let price = "?";
                    if info.contains("Rates from : ") {
                        // TODO(source line 35): the string method `.split()` is not translated
                        //     price = info.split("Rates from : ")[1].split(" Avg/Night")[0]
                    }
                    // TODO(source line 36): 'name' is not defined because its assignment was not converted
                    //     print("* %s => %s" % (name, price))
                }
            }
            // TODO(source line 37): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
