//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_drag_and_drop`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use std::time::Duration;

use seleniumbase_rs::browser::config::DriverMode;
use seleniumbase_rs::testing::{Sb, SbCdp, rstest, sb, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_drag_and_drop_1(sb: Sb) -> Result<()> {
    sb.configure(|s| s.session.mode = Some(DriverMode::Uc))
        .run(async |sb| {
            let url = "https://seleniumbase.io/other/drag_and_drop";
            Box::pin(sb.uc_open_with_reconnect(url)).await?;
            sb.assert_element_not_visible("#div1 img#drag1").await?;
            sb.drag_and_drop("#drag1", "#div1").await?;
            sb.assert_element("#div1 img#drag1").await?;
            sb.sleep(Duration::from_secs(1)).await;
            Ok(())
        })
        .await
}

#[rstest]
#[tokio::test]
async fn raw_drag_and_drop_2(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://seleniumbase.io/other/drag_and_drop";
            page.goto(url).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.bring_to_front().await?;
            tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
            page.locator("#div1 img#drag1")
                .expect()
                .not()
                .to_be_visible()
                .await?;
            page.locator("#drag1")
                .drag_to(&page.locator("#div1"))
                .await?;
            page.locator("#div1 img#drag1")
                .expect()
                .to_be_visible()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}

#[rstest]
#[tokio::test]
async fn raw_drag_and_drop_3(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://seleniumbase.io/other/drag_and_drop";
            page.goto(url).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.bring_to_front().await?;
            tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
            page.locator("#div1 img#drag1")
                .expect()
                .not()
                .to_be_visible()
                .await?;
            page.locator("#drag1")
                .drag_to(&page.locator("#div1"))
                .await?;
            page.locator("#div1 img#drag1")
                .expect()
                .to_be_visible()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}

#[rstest]
#[tokio::test]
async fn raw_drag_and_drop_4(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://seleniumbase.io/other/drag_and_drop";
            let fresh = page.browser().new_page_at(url).await?;
            page.close().await?;
            let page = fresh;
            page.bring_to_front().await?;
            tokio::time::sleep(tokio::time::Duration::from_millis(300)).await;
            page.locator("#div1 img#drag1")
                .expect()
                .not()
                .to_be_visible()
                .await?;
            page.locator("#drag1")
                .drag_to(&page.locator("#div1"))
                .await?;
            page.locator("#div1 img#drag1")
                .expect()
                .to_be_visible()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}
