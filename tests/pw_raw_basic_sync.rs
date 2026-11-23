//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_basic_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_basic_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // TODO(source line 5): SeleniumBase CDP method 'get_endpoint_url' needs manual migration
            //     endpoint_url = sb.get_endpoint_url()
            // TODO(source line 7): this `with` block is not translated: its body follows without the context manager
            //     with sync_playwright() as p:
            // TODO(source line 8): `p.chromium` is not translated
            //     browser = p.chromium.connect_over_cdp(endpoint_url)
            // TODO(source line 9): `browser.contexts` is not translated
            //     page = browser.contexts[0].pages[0]
            // TODO(source line 10): `page.goto()` is not translated
            //     page.goto("https://seleniumbase.io/simple/login")
            // TODO(source line 11): `page.fill()` is not translated
            //     page.fill("#username", "demo_user")
            // TODO(source line 12): `page.fill()` is not translated
            //     page.fill("#password", "secret_pass")
            // TODO(source line 13): `page.click()` is not translated
            //     page.click("#log-in")
            // TODO(source line 14): `page.wait_for_selector()` is not translated
            //     page.wait_for_selector("h1")
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}
