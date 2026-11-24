//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_mfa_login`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_mfa_login(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://seleniumbase.io/realworld/login";
            page.goto(url).await?;
            page.locator("#username").type_text("demo_user").await?;
            page.locator("#password").type_text("secret_pass").await?;
            page.locator("#totpcode").fill("GAXG2MTEOR3DMMDG").await?;
            page.locator("h1")
                .expect()
                .to_contain_text("Welcome!")
                .await?;
            page.locator("a:contains(\"This Page\")").click().await?;
            page.locator("h1").flash().await?;
            page.locator("img#image1").flash().await?;
            Ok(())
        })
        .await
}
