//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_turnstile`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::browser::config::DriverMode;
use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_turnstile(sb: Sb) -> Result<()> {
    sb.configure(|s| s.session.mode = Some(DriverMode::Uc))
        .run(async |sb| {
            let url = "https://seleniumbase.io/apps/turnstile";
            Box::pin(sb.uc_open_with_reconnect(url)).await?;
            sb.solve_captcha().await?;
            sb.assert_element("img#captcha-success").await?;
            sb.set_messenger_theme(seleniumbase_rs::sb_cdp::MessengerLocation::TopLeft)
                .await?;
            sb.post_message("SeleniumBase wasn't detected")
                .duration(tokio::time::Duration::from_secs(3))
                .await?;
            sb.save_screenshot_to_logs().await?;
            Ok(())
        })
        .await
}
