//! Example of using CDP Mode without WebDriver

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_cdp(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://www.priceline.com/";
            page.goto(url).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
            page.evaluate("document.querySelectorAll('a[target]').forEach(el => el.setAttribute('target', '_self'))").await?;
            page.locator("#link_header_nav_experiences").click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.5)).await;
            page.evaluate("document.querySelectorAll('msm-cookie-banner').forEach(el => el.remove())").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.5)).await;
            let location = "Amsterdam";
            let where_to = "div[data-automation*=\"experiences\"] input";
            let button = "button[data-automation*=\"experiences-search\"]";
            page.locator("body")
                .expect()
                .to_contain_text("Where to?")
                .await?;
            page.locator(where_to).click().await?;
            page.locator(where_to).send_keys(location).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator(button).click().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            println!("{}", page.title().await?);
            println!("************");
            for _step in 0..8 {
                page.scroll(Scroll::By(50.0)).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.2)).await;
            }
            let cards = page
                .locator("span[data-automation*=\"product-list-card\"]")
                .all_waiting()
                .await?;
            if cards.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected at least one Priceline experience card for '{location}'"
                )));
            }
            for card in &cards {
                let text = card.text().await?;
                println!("* {text}");
            }
            Ok(())
        })
        .await
}
