//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_ipify_gha`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb, sb_cdp, Sb, SbCdp};
use seleniumbase_rs::{tokio, Result};

// TODO(source line 10): this statement outside a test is not converted
// TODO(source line 16): this statement outside a test is not converted

#[rstest]
#[tokio::test]
async fn raw_ipify_gha_1(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // SB(): the browser settings come from the SB_* variables and the settings file
        // Regular Mode (no proxy)
        sb.open("https://api.ipify.org").await?;
        println!("Full IP from ipify:");
        // TODO(source line 8): SeleniumBase method 'get_page_source' needs manual migration
        //     print(sb.get_page_source())
        Ok(())
    })
    .await
}

#[rstest]
#[tokio::test]
async fn raw_ipify_gha_2(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // SB(proxy=proxy): the browser settings come from the SB_* variables and the settings file
        // Regular Mode (no proxy)
        // Get proxy from GitHub Secrets
        // Confirm that proxy was obtained from GitHub Secrets
        // Regular Mode with proxy from GitHub Secrets
        sb.open("https://api.ipify.org").await?;
        println!("Full IP from ipify:");
        // TODO(source line 25): SeleniumBase method 'get_page_source' needs manual migration
        //     print(sb.get_page_source())
        Ok(())
    })
    .await
}

#[rstest]
#[tokio::test]
async fn raw_ipify_gha_3(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(proxy=proxy, uc=True): the browser settings come from the SB_* variables and the settings file
            // Regular Mode (no proxy)
            // Get proxy from GitHub Secrets
            // Confirm that proxy was obtained from GitHub Secrets
            // Regular Mode with proxy from GitHub Secrets
            // CDP Mode with proxy from GitHub Secrets
            page.goto("https://api.ipify.org").await?;
            println!("Full IP from ipify:");
            // TODO(source line 31): SeleniumBase CDP method 'get_page_source' needs manual migration
            //     print(sb.get_page_source())
            Ok(())
        })
        .await
}
