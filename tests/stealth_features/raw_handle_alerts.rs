//! An example of handling alerts in CDP Mode.

use seleniumbase_rs::sb_cdp::Key;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_handle_alerts(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://the-internet.herokuapp.com/javascript_alerts")
                .await?;
            page.locator("button[onclick=\"jsAlert()\"]")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.keyboard().press(Key::Enter).await?;
            page.locator("#result")
                .expect()
                .to_contain_text("You successfully clicked an alert")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button[onclick=\"jsConfirm()\"]")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.keyboard().press(Key::Escape).await?;
            page.locator("#result")
                .expect()
                .to_contain_text("You clicked: Cancel")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("button[onclick=\"jsPrompt()\"]")
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.keyboard()
                .type_text("Here is my prompt answer")
                .await?;
            page.keyboard().press(Key::Enter).await?;
            page.locator("#result")
                .expect()
                .to_contain_text("You entered: Here is my prompt answer")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}
