//! UC Mode has PyAutoGUI methods for CAPTCHA-bypass.

use std::time::Duration;

use seleniumbase_rs::browser::config::DriverMode;
use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_antibot_login(sb: Sb) -> Result<()> {
    sb.configure(|s| s.session.mode = Some(DriverMode::Uc))
        .run(async |sb| {
            let url = "https://seleniumbase.io/antibot/login";
            Box::pin(sb.uc_open_with_disconnect(url)).await?;
            sb.press_key("tab").await?;
            sb.press_keys("input:focus", "demo_user").await?;
            sb.press_key("tab").await?;
            sb.press_keys("input:focus", "secret_pass").await?;
            sb.press_key("tab").await?;
            sb.press_key("space").await?;
            sb.sleep(Duration::from_millis(1500)).await;
            sb.press_key("tab").await?;
            sb.press_key("enter").await?;
            sb.sleep(Duration::from_millis(1800)).await;
            sb.reconnect().await?;
            sb.assert_text("Welcome!", "h1").await?;
            sb.set_messenger_theme(seleniumbase_rs::sb_cdp::MessengerLocation::BottomCenter)
                .await?;
            sb.post_message("SeleniumBase wasn't detected!").await?;
            Ok(())
        })
        .await
}
