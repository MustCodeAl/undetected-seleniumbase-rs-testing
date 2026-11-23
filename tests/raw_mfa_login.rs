//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_mfa_login`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_mfa_login(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://seleniumbase.io/realworld/login";
            page.locator("#username").type_text("demo_user").await?;
            page.locator("#password").type_text("secret_pass").await?;
            // TODO(source line 7): SeleniumBase CDP method 'enter_mfa_code' needs manual migration
            //     sb.enter_mfa_code("#totpcode", "GAXG2MTEOR3DMMDG")
            page.locator("h1").expect().to_contain_text("Welcome!").await?;
            page.locator("a:contains(\"This Page\")").click().await?;
            page.locator("h1").flash().await?;
            page.locator("img#image1").flash().await?;
            // TODO(source line 12): `sb.driver` has no Rust equal
            //     sb.driver.stop()
            Ok(())
        })
        .await
}
