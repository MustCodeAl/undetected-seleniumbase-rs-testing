//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_turnstile`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_turnstile(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
        let url = "https://seleniumbase.io/apps/turnstile";
        sb.uc_open_with_reconnect(url).await?;
        sb.solve_captcha().await?;
        sb.assert_element("img#captcha-success").await?;
        sb.set_messenger_theme(seleniumbase_rs::sb_cdp::MessengerLocation::TopLeft)
            .await?;
        sb.post_message("SeleniumBase wasn't detected")
            .duration(std::time::Duration::from_secs(3))
            .await?;
        sb.save_screenshot_to_logs().await?;
        Ok(())
    })
    .await
}
