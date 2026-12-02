//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_uc_mode`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};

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
        sb.set_messenger_theme(seleniumbase_rs::sb_cdp::MessengerLocation::BottomCenter)
            .await?;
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
        sb.solve_captcha().await?;
        sb.sleep(2.0).await;
        sb.assert_element("input[name*=\"email\"]").await?;
        let page_title_2 = sb.title().await?;
        println!("{}", page_title_2);
        sb.assert_element("input[name*=\"login\"]").await?;
        sb.set_messenger_theme(seleniumbase_rs::sb_cdp::MessengerLocation::BottomCenter)
            .await?;
        sb.post_message("SeleniumBase wasn't detected!").await?;
        Ok(())
    })
    .await
}
