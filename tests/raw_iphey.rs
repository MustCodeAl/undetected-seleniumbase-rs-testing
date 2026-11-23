//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_iphey`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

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
            page.locator(trustworthy).expect().to_contain_text("Trustworthy").await?;
            // TODO(source line 10): the 'loops' argument needs manual migration
            //     sb.highlight(trustworthy, loops=10, scroll=False)
            let items = page.locator("a[style*=\"check-circle\"]").all_waiting().await?;
            // TODO(source line 12): assert_true takes one value
            //     sb.assert_true(len(items) == 5, "Expecting 5 checks!")
            for item in &items {
                // TODO(source line 14): `.flash()` with keyword arguments is not translated
                //     item.flash(color="44CC88")
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            }
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            // TODO(source line 17): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
