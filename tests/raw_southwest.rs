//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_southwest`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_southwest(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", ad_block=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.southwest.com/air/booking/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.8)).await;
            let origin = "BOS";
            let destination = "MDW";
            // TODO(source line 9): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible("button#onetrust-accept-btn-handler")
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
            // TODO(source line 11): SeleniumBase CDP method 'gui_click_element' needs manual migration
            //     sb.gui_click_element("input#originationAirportCode")
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            // TODO(source line 13): the element method `.clear_input()` is not translated
            //     sb.select("input#originationAirportCode").clear_input()
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            // TODO(source line 15): SeleniumBase CDP method 'uc_gui_press_keys' needs manual migration
            //     sb.uc_gui_press_keys(" " + "\n")
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
            // TODO(source line 17): SeleniumBase CDP method 'gui_click_element' needs manual migration
            //     sb.gui_click_element("input#originationAirportCode")
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.4)).await;
            // TODO(source line 19): SeleniumBase CDP method 'uc_gui_press_keys' needs manual migration
            //     sb.uc_gui_press_keys(origin + "\n")
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.4)).await;
            // TODO(source line 21): SeleniumBase CDP method 'gui_click_element' needs manual migration
            //     sb.gui_click_element("h1")
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.3)).await;
            // TODO(source line 23): SeleniumBase CDP method 'gui_click_element' needs manual migration
            //     sb.gui_click_element("input#destinationAirportCode")
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            // TODO(source line 25): the element method `.clear_input()` is not translated
            //     sb.select("input#destinationAirportCode").clear_input()
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            // TODO(source line 27): SeleniumBase CDP method 'uc_gui_press_keys' needs manual migration
            //     sb.uc_gui_press_keys(destination + "\n")
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.4)).await;
            // TODO(source line 29): SeleniumBase CDP method 'gui_click_element' needs manual migration
            //     sb.gui_click_element("h1")
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            // TODO(source line 31): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible("button#onetrust-accept-btn-handler")
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.1)).await;
            page.locator("form button[data-test=\"submitField\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            page.locator("button[aria-labelledby*=\"nearby-airport-drawer-\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(4.0)).await;
            let day = page.locator("[aria-current=\"true\"] span[class*=\"cal\"]").text().await?;
            println!("{}", format!("**** Flights from {} to {} ****", origin, destination));
            let flights = page.locator("li.air-booking-select-detail").all_waiting().await?;
            for flight in &flights {
                let text = flight.text().await?;
                let info = text;
                // TODO(source line 42): the string method `.split()` is not translated
                //     departs = info.split("Departs")[-1].split("M")[0].strip() + "M"
                // TODO(source line 43): the string method `.split()` is not translated
                //     arrives = info.split("Arrives")[-1].split("M")[0].strip() + "M"
                let text_2 = flight.locator(".flight-stops-badge").text().await?;
                let stops = text_2;
                let text_3 = flight.locator("[class*=\"flight-duration\"]").text().await?;
                let duration = text_3;
                let p_elm = flight.locator("span.currency span[aria-hidden]");
                // TODO(source line 47): this value cannot be used as a condition
                //     not p_elm
                if false {
                    continue;
                }
                let text_4 = p_elm.text().await?;
                let price = text_4;
                // TODO(source line 50): 'departs' is not defined because its assignment was not converted
                //     print(f"* {day}, {departs} -> {arrives} ({stops}: {duration}) {price}")
            }
            // TODO(source line 51): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
