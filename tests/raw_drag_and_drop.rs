//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_drag_and_drop`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb, sb_cdp, Sb, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_drag_and_drop_1(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // SB(uc=True, test=True, incognito=True, xvfb_metrics="1920,1080"): the browser settings come from the SB_* variables and the settings file
        // UC Mode
        let url = "https://seleniumbase.io/other/drag_and_drop";
        // TODO(source line 8): SeleniumBase method 'uc_open_with_reconnect' needs manual migration
        //     sb.uc_open_with_reconnect(url)
        sb.assert_element_not_visible("#div1 img#drag1").await?;
        sb.drag_and_drop("#drag1", "#div1").await?;
        sb.assert_element("#div1 img#drag1").await?;
        sb.sleep(1.0).await;
        Ok(())
    })
    .await
}

#[rstest]
#[tokio::test]
async fn raw_drag_and_drop_2(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, incognito=True): the browser settings come from the SB_* variables and the settings file
            // UC Mode
            // CDP Mode
            let url = "https://seleniumbase.io/other/drag_and_drop";
            page.goto(url).await?;
            page.locator("#div1 img#drag1").expect().not().to_be_visible().await?;
            page.locator("#drag1").drag_to(&page.locator("#div1")).await?;
            page.locator("#div1 img#drag1").expect().to_be_visible().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}

#[rstest]
#[tokio::test]
async fn raw_drag_and_drop_3(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, incognito=True): the browser settings come from the SB_* variables and the settings file
            // UC Mode
            // CDP Mode
            // CDP Mode reconnected
            let url = "https://seleniumbase.io/other/drag_and_drop";
            page.goto(url).await?;
            // TODO(source line 28): SeleniumBase CDP method 'reconnect' needs manual migration
            //     sb.reconnect()
            page.locator("#div1 img#drag1").expect().not().to_be_visible().await?;
            page.locator("#drag1").drag_to(&page.locator("#div1")).await?;
            page.locator("#div1 img#drag1").expect().to_be_visible().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}

#[rstest]
#[tokio::test]
async fn raw_drag_and_drop_4(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, incognito=True, xvfb_metrics="1920,1080"): the browser settings come from the SB_* variables and the settings file
            // UC Mode
            // CDP Mode
            // CDP Mode reconnected
            // CDP Mode reconnected with clean tab and custom code
            let url = "https://seleniumbase.io/other/drag_and_drop";
            let page = page.browser().new_page().await?;
            let page = page.browser().pages().await?.remove(0);
            // TODO(source line 42): SeleniumBase CDP method 'close_active_tab' needs manual migration
            //     sb.close_active_tab()
            // TODO(source line 43): SeleniumBase CDP method 'switch_to_newest_tab' needs manual migration
            //     sb.switch_to_newest_tab()
            // TODO(source line 44): SeleniumBase CDP method 'reconnect' needs manual migration
            //     sb.reconnect()
            page.locator("#div1 img#drag1").expect().not().to_be_visible().await?;
            page.locator("#drag1").drag_to(&page.locator("#div1")).await?;
            page.locator("#div1 img#drag1").expect().to_be_visible().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}
