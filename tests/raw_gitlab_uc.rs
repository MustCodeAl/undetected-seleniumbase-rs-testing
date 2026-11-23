//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_gitlab_uc`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_gitlab_uc(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
            let url = "https://gitlab.com/users/sign_in";
            page.goto(url).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            // TODO(source line 8): SeleniumBase CDP method 'solve_captcha' needs manual migration
            //     sb.solve_captcha()
            // TODO(source line 9): a timeout needs manual migration: the assertion waits for the default timeout (set_timeout)
            //     sb.assert_text("Username", '[for="user_login"]', timeout=3)
            page.locator("label[for=\"user_login\"]").expect().to_be_visible().await?;
            page.locator("button:contains(\"Sign in\")").flash().await?;
            page.locator("h1:contains(\"GitLab\")").flash().await?;
            // TODO(source line 13): SeleniumBase CDP method 'post_message' needs manual migration
            //     sb.post_message("SeleniumBase wasn't detected", duration=4)
            println!("Success! Website did not detect SeleniumBase!");
            Ok(())
        })
        .await
}
