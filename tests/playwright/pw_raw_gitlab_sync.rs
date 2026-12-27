//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test pw_raw_gitlab_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::State;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_gitlab_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://gitlab.com/users/sign_in").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            page.locator("label[for=\"user_login\"]").click().await?;
            page.locator("[data-testid=\"sign-in-button\"]")
                .wait_for(State::Visible)
                .await?;
            page.locator("#user_login").fill("Username").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            Ok(())
        })
        .await
}
