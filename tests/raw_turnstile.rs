//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_turnstile`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb, Sb};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_turnstile(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
        let url = "https://seleniumbase.io/apps/turnstile";
        // TODO(source line 5): SeleniumBase method 'uc_open_with_reconnect' needs manual migration
        //     sb.uc_open_with_reconnect(url)
        // TODO(source line 6): SeleniumBase method 'uc_gui_click_captcha' needs manual migration
        //     sb.uc_gui_click_captcha()
        // TODO(source line 7): a timeout needs manual migration: the assertion waits for the default timeout (set_timeout)
        //     sb.assert_element("img#captcha-success", timeout=3)
        // TODO(source line 8): SeleniumBase method 'set_messenger_theme' needs manual migration
        //     sb.set_messenger_theme(location="top_left")
        // TODO(source line 9): the 'duration' argument needs manual migration
        //     sb.post_message("SeleniumBase wasn't detected", duration=3)
        sb.save_screenshot_to_logs().await?;
        Ok(())
    })
    .await
}
