//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_turnstile_cdp_mode`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_turnstile_cdp_mode(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://seleniumbase.io/apps/turnstile").await?;
            page.solve_captcha().await?;
            page.with_timeout(tokio::time::Duration::from_secs(3))
                .locator("img#captcha-success")
                .expect()
                .to_be_visible()
                .await?;
            page.set_messenger_theme(seleniumbase_rs::sb_cdp::MessengerLocation::TopLeft)
                .await?;
            page.post_message(
                "SeleniumBase wasn't detected",
                &seleniumbase_rs::sb_cdp::MessageOptions {
                    duration: tokio::time::Duration::from_secs(3),
                    ..seleniumbase_rs::sb_cdp::MessageOptions::default()
                },
            )
            .await?;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
