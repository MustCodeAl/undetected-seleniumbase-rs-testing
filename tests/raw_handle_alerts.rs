//! An example of handling alerts in CDP Mode.

use seleniumbase_rs::sb_cdp::Key;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_handle_alerts(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://the-internet.herokuapp.com/javascript_alerts")
                .await?;
            page.locator("button[onclick=\"jsAlert()\"]")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.keyboard().press(Key::Enter).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button[onclick=\"jsConfirm()\"]")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.keyboard().press(Key::Escape).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button[onclick=\"jsPrompt()\"]")
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.keyboard()
                .type_text("Here is my prompt answer")
                .await?;
            page.keyboard().press(Key::Enter).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}
