//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_bestwestern`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_bestwestern(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", guest=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.bestwestern.com/en_US.html").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            // TODO(source line 7): SeleniumBase CDP method 'click_if_visible' needs manual migration
            //     sb.click_if_visible(".onetrust-close-btn-handler")
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("input#destination-input").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            let location = "Palm Springs, CA, USA";
            page.locator("input#destination-input").send_keys(location).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("ul#google-suggestions li").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button#btn-modify-stay-update").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(4.0)).await;
            page.locator("label#available-label").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            println!("{}", format!("Best Western Hotels in {}:", location));
            let summary_details = page.locator("#summary-details-column").text().await?;
            // TODO(source line 22): the string method `.split()` is not translated
            //     dates = summary_details.split("DESTINATION")[-1]
            // TODO(source line 23): `dates.split()` is not translated
            //     dates = dates.split(" CHECK-OUT")[0].strip() + " CHECK-OUT"
            // TODO(source line 24): `dates.replace()` is not translated
            //     dates = dates.replace(" ", " ")
            // TODO(source line 25): 'dates' is not defined because its assignment was not converted
            //     print("(Dates: %s)" % dates)
            let flip_cards = page.locator(".flipCard").all_waiting().await?;
            for (i, flip_card) in flip_cards.iter().enumerate() {
                let hotel = flip_card.locator(".hotelName");
                let price = flip_card.locator(".priceSection");
                // TODO(source line 30): this value cannot be used as a condition
                //     hotel and price
                if false {
                    let text = hotel.text().await?;
                    let text_2 = price.text().await?;
                    println!("{}", format!("* {}: {} => {}", i + 1, text.trim(), text_2.trim()));
                }
            }
            // TODO(source line 34): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
