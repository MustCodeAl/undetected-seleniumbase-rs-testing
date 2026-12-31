//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_tiktok`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_tiktok(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.tiktok.com/@startrek?lang=en")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
            page.locator("button[data-close-button=\"true\"]")
                .click_if_visible()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.3)).await;
            let text = page.locator("h2[data-e2e=\"user-bio\"]").text().await?;
            if text.trim().is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected non-empty TikTok user bio",
                ));
            }
            println!("*** {text}");
            page.locator("button:contains(\"Refresh\")")
                .click_if_visible()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.3)).await;
            for _step in 0..33 {
                page.scroll(Scroll::By(33.0)).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.03)).await;
            }
            let items = page.locator("picture img").all_waiting().await?;
            if items.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected at least one TikTok profile image item",
                ));
            }
            for (index, item) in items.iter().enumerate() {
                let alt = item.attribute("alt").await?.unwrap_or_default();
                println!("* {index}: {alt}");
            }
            println!("*** {} total items found!", items.len());
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
