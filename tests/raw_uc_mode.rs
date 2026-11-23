//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_uc_mode`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb, Sb};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_uc_mode_1(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // SB(uc=True, test=True, incognito=True): the browser settings come from the SB_* variables and the settings file
        sb.goto("https://seleniumbase.io/hobbit/login").await?;
        sb.sleep(1.0).await;
        sb.click("button span#mySpan").await?;
        sb.sleep(1.5).await;
        let current_url = sb.current_url().await?;
        println!("{}", current_url);
        sb.assert_text("Welcome to Middle Earth!", "h1").await?;
        // TODO(source line 10): SeleniumBase method 'set_messenger_theme' needs manual migration
        //     sb.set_messenger_theme(location="bottom_center")
        sb.post_message("SeleniumBase wasn't detected!").await?;
        Ok(())
    })
    .await
}

#[rstest]
#[tokio::test]
async fn raw_uc_mode_2(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // SB(uc=True, test=True, incognito=True): the browser settings come from the SB_* variables and the settings file
        sb.goto("https://www.virtualmanager.com/en/login").await?;
        sb.sleep(1.5).await;
        let page_title = sb.title().await?;
        println!("{}", page_title);
        // TODO(source line 17): SeleniumBase method 'solve_captcha' needs manual migration
        //     sb.solve_captcha() // Only used if needed
        sb.sleep(2.0).await;
        sb.assert_element("input[name*=\"email\"]").await?;
        let page_title_2 = sb.title().await?;
        println!("{}", page_title_2);
        sb.assert_element("input[name*=\"login\"]").await?;
        // TODO(source line 22): SeleniumBase method 'set_messenger_theme' needs manual migration
        //     sb.set_messenger_theme(location="bottom_center")
        sb.post_message("SeleniumBase wasn't detected!").await?;
        Ok(())
    })
    .await
}
