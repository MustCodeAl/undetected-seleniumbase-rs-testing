//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_gitlab`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_gitlab(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://gitlab.com/users/sign_in").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            page.solve_captcha().await?;
            page.with_timeout(tokio::time::Duration::from_secs(3))
                .locator("[for=\"user_login\"]")
                .expect()
                .to_contain_text("Username")
                .await?;
            page.locator("label[for=\"user_login\"]")
                .expect()
                .to_be_visible()
                .await?;
            page.locator("button:contains(\"Sign in\")").flash().await?;
            page.locator("h1:contains(\"GitLab\")").flash().await?;
            page.post_message(
                "SeleniumBase wasn't detected",
                &seleniumbase_rs::sb_cdp::MessageOptions {
                    duration: tokio::time::Duration::from_secs(4),
                    ..seleniumbase_rs::sb_cdp::MessageOptions::default()
                },
            )
            .await?;
            println!("Success! Website did not detect SeleniumBase!");
            page.screenshot().await?;
            Ok(())
        })
        .await
}
