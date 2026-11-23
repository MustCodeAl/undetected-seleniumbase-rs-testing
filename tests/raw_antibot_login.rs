//! UC Mode has PyAutoGUI methods for CAPTCHA-bypass.

use seleniumbase_rs::testing::{rstest, sb, Sb};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_antibot_login(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
        let url = "https://seleniumbase.io/antibot/login";
        // TODO(source line 6): SeleniumBase method 'uc_open_with_disconnect' needs manual migration
        //     sb.uc_open_with_disconnect(url, 2.15)
        // TODO(source line 7): SeleniumBase method 'uc_gui_write' needs manual migration
        //     sb.uc_gui_write("\t" + "demo_user")
        // TODO(source line 8): SeleniumBase method 'uc_gui_write' needs manual migration
        //     sb.uc_gui_write("\t" + "secret_pass")
        // TODO(source line 9): SeleniumBase method 'uc_gui_press_keys' needs manual migration
        //     sb.uc_gui_press_keys("\t" + " ") // For Single-char keys
        sb.sleep(1.5).await;
        // TODO(source line 11): SeleniumBase method 'uc_gui_press_keys' needs manual migration
        //     sb.uc_gui_press_keys(["\t", "ENTER"]) // Multi-char keys
        // TODO(source line 12): SeleniumBase method 'reconnect' needs manual migration
        //     sb.reconnect(1.8)
        sb.assert_text("Welcome!", "h1").await?;
        // TODO(source line 14): SeleniumBase method 'set_messenger_theme' needs manual migration
        //     sb.set_messenger_theme(location="bottom_center")
        sb.post_message("SeleniumBase wasn't detected!").await?;
        Ok(())
    })
    .await
}
