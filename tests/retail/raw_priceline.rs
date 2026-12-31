//! Priceline does a lot of A/B testing. Selectors change frequently.

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_priceline(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.priceline.com").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            let mut input_selector = "input[name=\"endLocation\"]";
            let is_present = page
                .locator(input_selector)
                .count()
                .await
                .is_ok_and(|count| count > 0);
            if !is_present {
                input_selector = "div.location-input input";
            }
            page.locator(input_selector).click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.2)).await;
            let location = "Portland, OR";
            let selection = "span:contains(\"Oregon, United States\")";
            page.locator(input_selector).type_text(location).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.5)).await;
            page.locator(selection).click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.4)).await;
            page.scroll(Scroll::By(25.0)).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.2)).await;
            let overlay_close = "[aria-label*=\"Overlay\"] [title=\"Close\"]";
            let mut calendar_close = "button[aria-label=\"Dismiss calendar\"]";
            let calendar_present = page
                .locator(calendar_close)
                .count()
                .await
                .is_ok_and(|count| count > 0);
            if !calendar_present {
                calendar_close = "[data-mode=\"range\"] span.px-1";
            }
            page.locator(overlay_close).click_if_visible().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.3)).await;
            page.locator(calendar_close).click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.3)).await;
            page.locator(overlay_close).click_if_visible().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.3)).await;
            page.locator("form button[type=\"submit\"]").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(4.8)).await;
            let page = if page.browser().pages().await?.len() > 1 {
                page.close().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.6)).await;
                page.browser().newest_page().await?
            } else {
                page.clone()
            };
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.8)).await;
            for y in 1_u16..9 {
                page.scroll(Scroll::To(f64::from(y * 200))).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.4)).await;
            }
            let hotels = page
                .locator("div[data-vis-key*=\"content\"]")
                .all_waiting()
                .await?;
            let mut count = 0;
            for hotel in &hotels {
                let title = hotel.locator("h3");
                let Ok(title_text) = title.text().await else {
                    continue;
                };
                if title_text.trim().is_empty() {
                    continue;
                }
                let price = hotel.locator(".text-heading4");
                let Ok(price_body) = price.text().await else {
                    continue;
                };
                if price_body.trim().is_empty() {
                    continue;
                }
                count += 1;
                let price_text = price_body.replace(' ', "");
                println!("* {count}: {title_text} => {price_text}");
            }
            if count == 0 {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected at least one Priceline hotel result for '{location}'"
                )));
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
