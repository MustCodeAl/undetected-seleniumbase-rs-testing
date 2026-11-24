//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_iphey`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_iphey(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, guest=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://iphey.com").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(7.0)).await;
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
                return Err(seleniumbase_rs::SeleniumBaseError::AssertionFailed(
                    "Expecting 5 checks!".to_owned(),
                ));
            }
            for item in &items {
                item.flash().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            }
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
