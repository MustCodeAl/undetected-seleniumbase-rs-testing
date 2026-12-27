//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_pixelscan`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_pixelscan(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://pixelscan.net/fingerprint-check").await?;
            page.evaluate(
                "document.querySelectorAll('div.header-promo').forEach(el => el.remove())",
            )
            .await?;
            page.evaluate(
                "document.querySelectorAll('pxlscn-dynamic-ad').forEach(el => el.remove())",
            )
            .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.8)).await;
            page.locator("pxlscn-bot-detection")
                .expect()
                .to_contain_text("No automated behavior")
                .await?;
            page.locator("pxlscn-fingerprint-masking")
                .expect()
                .to_contain_text("No masking detected")
                .await?;
            page.locator("span.status-success")
                .expect()
                .to_contain_text("consistent")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.5)).await;
            page.locator("span.status-success").flash().await?;
            page.locator("pxlscn-fingerprint-masking p").flash().await?;
            page.locator("pxlscn-bot-detection p").flash().await?;
            println!("Bot Not Detected");
            Ok(())
        })
        .await
}
