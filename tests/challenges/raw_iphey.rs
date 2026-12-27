//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_iphey`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_iphey(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://iphey.com").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(7.0)).await;
            let trustworthy = "#hero-status";
            page.locator(trustworthy).expect().to_be_visible().await?;
            page.locator(trustworthy)
                .expect()
                .to_contain_text("Trustworthy")
                .await?;
            for _highlight in 0..10 {
                page.locator(trustworthy).flash().await?;
            }
            let items = page
                .locator("a[style*=\"check-circle\"]")
                .all_waiting()
                .await?;
            if items.len() != 5 {
                return Err(seleniumbase_rs::SeleniumBaseError::assertion_failed(
                    "Expecting 5 checks!",
                ));
            }
            for item in &items {
                item.flash().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.2)).await;
            }
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
