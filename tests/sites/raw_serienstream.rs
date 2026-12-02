//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_serienstream`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_serienstream(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://serienstream.to/serie/24/staffel-1/episode-1";
            page.goto(url).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(4.0)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
