//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test uc_cdp_events`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use std::time::Duration;

use seleniumbase_rs::browser::config::DriverMode;
use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn uc_cdp_events(sb: Sb) -> Result<()> {
    sb.configure(|s| s.session.mode = Some(DriverMode::Uc))
        .run(async |sb| {
            Box::pin(sb.uc_open_with_reconnect("https://seleniumbase.io/apps/turnstile")).await?;
            sb.execute_cdp("Network.enable").await?;
            sb.solve_captcha().await?;
            sb.assert_element("img#captcha-success").await?;
            sb.refresh().await?;
            sb.sleep(Duration::from_secs(1)).await;
            Ok(())
        })
        .await
}
