//! An example of handling alerts in CDP Mode.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_handle_alerts(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://the-internet.herokuapp.com/javascript_alerts").await?;
            page.locator("button[onclick=\"jsAlert()\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 9): SeleniumBase CDP method 'uc_gui_press_key' needs manual migration
            //     sb.uc_gui_press_key("\n") // Accept Alert
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button[onclick=\"jsConfirm()\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 13): SeleniumBase CDP method 'uc_gui_press_key' needs manual migration
            //     sb.uc_gui_press_key("ESC") // Dismiss Alert
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button[onclick=\"jsPrompt()\"]").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 17): SeleniumBase CDP method 'uc_gui_write' needs manual migration
            //     sb.uc_gui_write("Here is my prompt answer\n")
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}
