//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_cdp_drivers`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_cdp_drivers(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
            // An example of switching between multiple tabs.
            let url1 = "https://seleniumbase.io/antibot/login";
            page.goto(url1).await?;
            let url2 = "https://seleniumbase.io/hobbit/login";
            let driver2 = page.browser().new_page().await?;
            driver2.goto(url2).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            let page = page.browser().default_page().await?;
            page.expect().to_contain_url("antibot").await?;
            println!("{}", page.url().await?);
            page.locator("input#username")
                .type_text("demo_user")
                .await?;
            page.locator("input#password")
                .type_text("secret_pass")
                .await?;
            page.locator("button").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("a#log-in").click().await?;
            page.locator("h1")
                .expect()
                .to_contain_text("Welcome!")
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            let page = driver2;
            page.expect().to_contain_url("hobbit").await?;
            println!("{}", page.url().await?);
            page.locator("button").click().await?;
            page.locator("html")
                .expect()
                .to_contain_text("Welcome to Middle Earth!")
                .await?;
            page.locator("img").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
