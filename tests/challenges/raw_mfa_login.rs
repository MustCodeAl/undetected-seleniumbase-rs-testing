//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_mfa_login`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::browser::config::DriverMode;
use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_mfa_login(sb: Sb) -> Result<()> {
    sb.configure(|s| s.session.mode = Some(DriverMode::Uc))
        .run(async |sb| {
            let url = "https://seleniumbase.io/realworld/login";
            sb.goto(url).await?;
            sb.type_text("#username", "demo_user").await?;
            sb.type_text("#password", "secret_pass").await?;
            sb.enter_mfa_code("#totpcode", "GAXG2MTEOR3DMMDG").await?;
            sb.assert_text("Welcome!", "h1").await?;
            sb.click("a:contains(\"This Page\")").await?;
            sb.highlight("h1").await?;
            sb.highlight("img#image1").await?;
            Ok(())
        })
        .await
}
