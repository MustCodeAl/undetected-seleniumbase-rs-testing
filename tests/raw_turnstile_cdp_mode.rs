//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_turnstile_cdp_mode`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_turnstile_cdp_mode(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://seleniumbase.io/apps/turnstile").await?;
            // TODO(source line 6): SeleniumBase CDP method 'uc_gui_click_captcha' needs manual migration
            //     sb.uc_gui_click_captcha()
            // TODO(source line 7): a timeout needs manual migration: the assertion waits for the default timeout (set_timeout)
            //     sb.assert_element("img#captcha-success", timeout=3)
            // TODO(source line 8): SeleniumBase CDP method 'set_messenger_theme' needs manual migration
            //     sb.set_messenger_theme(location="top_left")
            // TODO(source line 9): SeleniumBase CDP method 'post_message' needs manual migration
            //     sb.post_message("SeleniumBase wasn't detected", duration=3)
            // TODO(source line 10): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
