//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_turnstile_cdp_mode`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_turnstile_cdp_mode(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://seleniumbase.io/apps/turnstile").await?;
            page.solve_captcha().await?;
            page.with_timeout(std::time::Duration::from_secs(3))
                .locator("img#captcha-success")
                .expect()
                .to_be_visible()
                .await?;
            page.set_messenger_theme(seleniumbase_rs::sb_cdp::MessengerLocation::TopLeft)
                .await?;
            page.post_message(
                "SeleniumBase wasn't detected",
                &seleniumbase_rs::sb_cdp::MessageOptions {
                    duration: std::time::Duration::from_secs(3),
                    ..seleniumbase_rs::sb_cdp::MessageOptions::default()
                },
            )
            .await?;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
