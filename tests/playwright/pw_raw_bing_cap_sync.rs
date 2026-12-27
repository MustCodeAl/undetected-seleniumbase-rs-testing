//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test pw_raw_bing_cap_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_bing_cap_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://www.bing.com/turing/captcha/challenge")
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            Ok(())
        })
        .await
}
