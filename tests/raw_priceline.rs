//! Priceline does a lot of A/B testing. Selectors change frequently.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_priceline(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", guest=True, pls="none"): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.priceline.com").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            let mut input_selector = "input[name=\"endLocation\"]";
            // TODO(source line 9): SeleniumBase CDP method 'is_element_present' needs manual migration
            //     not sb.is_element_present(input_selector)
            if false {
                input_selector = "div.location-input input";
            }
            page.locator(input_selector).click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.2)).await;
            let location = "Portland, OR";
            let selection = "Oregon, United States"; // (Dropdown option)
            page.locator(input_selector).type_text(location).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
            page.locator(selection).click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.4)).await;
            // TODO(source line 19): SeleniumBase CDP method 'scroll_down' needs manual migration
            //     sb.scroll_down(25)
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            let overlay_close = "[aria-label*=\"Overlay\"] [title=\"Close\"]";
            let mut calendar_close = "button[aria-label=\"Dismiss calendar\"]";
            // TODO(source line 23): SeleniumBase CDP method 'is_element_visible' needs manual migration
            //     not sb.is_element_visible(calendar_close)
            if false {
                calendar_close = "[data-mode=\"range\"] span.px-1";
            }
            // TODO(source line 25): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible(overlay_close)
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.3)).await;
            page.locator(calendar_close).click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.3)).await;
            // TODO(source line 29): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible(overlay_close)
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.3)).await;
            page.locator("form button[type=\"submit\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(4.8)).await;
            // TODO(source line 33): SeleniumBase CDP method 'get_tabs' needs manual migration
            //     len(sb.get_tabs()) > 1
            if false {
                // TODO(source line 34): SeleniumBase CDP method 'close_active_tab' needs manual migration
                //     sb.close_active_tab()
                // TODO(source line 35): SeleniumBase CDP method 'switch_to_newest_tab' needs manual migration
                //     sb.switch_to_newest_tab()
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.6)).await;
            }
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.8)).await;
            for y in 1..9 {
                // TODO(source line 39): SeleniumBase CDP method 'scroll_to_y' needs manual migration
                //     sb.scroll_to_y(y * 200)
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.4)).await;
            }
            let hotels = page.locator("div[data-vis-key*=\"content\"]").all_waiting().await?;
            let mut count = 0;
            for hotel in &hotels {
                let title = hotel.locator("h3");
                // TODO(source line 45): this value cannot be used as a condition
                //     title
                if false {
                    let price = hotel.locator(".text-heading4");
                    // TODO(source line 47): this value cannot be used as a condition
                    //     price
                    if false {
                        count += 1;
                        let text = price.text().await?;
                        let price_text = text.replace(" ", "");
                        let text_2 = title.text().await?;
                        println!("{}", format!("* {}: {} => {}", count, text_2, price_text));
                    }
                }
            }
            if !(count != 0) {
                println!("No availability over the selected dates!");
            }
            // TODO(source line 53): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
