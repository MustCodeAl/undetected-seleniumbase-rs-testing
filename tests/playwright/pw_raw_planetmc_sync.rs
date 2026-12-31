//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test pw_raw_planetmc_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::State;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_planetmc_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                page.goto("https://www.planetminecraft.com/account/sign_in/")
                    .await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
                page.solve_captcha().await?;
                page.locator("input[disabled]")
                    .wait_for(State::Absent)
                    .await?;
                page.locator("input[name=\"login\"]")
                    .expect()
                    .to_be_visible()
                    .await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
                Ok(())
            }
            .await;
            attempt
        })
        .await
}
