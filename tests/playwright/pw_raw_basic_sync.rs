//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test pw_raw_basic_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_basic_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://seleniumbase.io/simple/login").await?;
            page.locator("#username").fill("demo_user").await?;
            page.locator("#password").fill("secret_pass").await?;
            page.locator("#log-in").click().await?;
            page.locator("h1")
                .expect()
                .to_contain_text("Welcome!")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}
