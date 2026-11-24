//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_tiktok`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_tiktok(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, guest=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.tiktok.com/@startrek?lang=en")
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            page.locator("button[data-close-button=\"true\"]")
                .click_if_visible()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.3)).await;
            let text = page.locator("h2[data-e2e=\"user-bio\"]").text().await?;
            println!("{}", format!("*** {}", text));
            page.locator("button:contains(\"Refresh\")")
                .click_if_visible()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.3)).await;
            for _step in 0..33 {
                page.scroll(Scroll::By(33.0)).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.03)).await;
            }
            let items = page.locator("picture img").all_waiting().await?;
            for (index, item) in items.iter().enumerate() {
                let alt = item.attribute("alt").await?.unwrap_or_default();
                println!("* {index}: {alt}");
            }
            println!("{}", format!("*** {} total items found!", items.len()));
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
