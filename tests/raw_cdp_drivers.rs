//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_cdp_drivers`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_cdp_drivers(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
            // An example of switching between multiple drivers
            let url1 = "https://seleniumbase.io/antibot/login";
            page.goto(url1).await?;
            let url2 = "https://seleniumbase.io/hobbit/login";
            // TODO(source line 8): SeleniumBase CDP method 'get_new_driver' needs manual migration
            //     driver2 = sb.get_new_driver(undetectable=True)
            page.goto(url2).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 11): SeleniumBase CDP method 'switch_to_default_driver' needs manual migration
            //     sb.switch_to_default_driver()
            page.expect().to_contain_url("antibot").await?;
            // TODO(source line 13): SeleniumBase CDP method 'get_current_url' needs manual migration
            //     print(sb.get_current_url())
            page.locator("input#username").type_text("demo_user").await?;
            page.locator("input#password").type_text("secret_pass").await?;
            page.locator("button").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("a#log-in").click().await?;
            page.locator("h1").expect().to_contain_text("Welcome!").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            // TODO(source line 21): SeleniumBase CDP method 'switch_to_driver' needs manual migration
            //     sb.switch_to_driver(driver2)
            page.expect().to_contain_url("hobbit").await?;
            // TODO(source line 23): SeleniumBase CDP method 'get_current_url' needs manual migration
            //     print(sb.get_current_url())
            page.locator("button").click().await?;
            page.locator("html").expect().to_contain_text("Welcome to Middle Earth!").await?;
            page.locator("img").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            // TODO(source line 28): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
