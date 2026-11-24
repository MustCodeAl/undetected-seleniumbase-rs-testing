//! UC Mode has PyAutoGUI methods for CAPTCHA-bypass.

use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_antibot_login(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
        let url = "https://seleniumbase.io/antibot/login";
        sb.uc_open_with_disconnect(url).await?;
        sb.press_key("tab").await?;
        sb.press_keys("input:focus", "demo_user").await?;
        sb.press_key("tab").await?;
        sb.press_keys("input:focus", "secret_pass").await?;
        sb.press_key("tab").await?;
        sb.press_key("space").await?;
        sb.sleep(1.5).await;
        sb.press_key("tab").await?;
        sb.press_key("enter").await?;
        sb.sleep(1.8).await;
        sb.reconnect().await?;
        sb.assert_text("Welcome!", "h1").await?;
        sb.set_messenger_theme(seleniumbase_rs::sb_cdp::MessengerLocation::BottomCenter)
            .await?;
        sb.post_message("SeleniumBase wasn't detected!").await?;
        Ok(())
    })
    .await
}
