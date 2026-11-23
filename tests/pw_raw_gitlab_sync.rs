//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_gitlab_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_gitlab_sync(sb_cdp: SbCdp) -> Result<()> {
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
            //     page.goto("https://gitlab.com/users/sign_in")
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            // TODO(source line 12): SeleniumBase CDP method 'solve_captcha' needs manual migration
            //     sb.solve_captcha()
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 14): `page.locator()` is not translated
            //     page.locator('label[for="user_login"]').click()
            // TODO(source line 15): `page.wait_for_selector()` is not translated
            //     page.wait_for_selector('[data-testid="sign-in-button"]')
            // TODO(source line 16): `page.locator()` is not translated
            //     page.locator("#user_login").fill("Username")
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            Ok(())
        })
        .await
}
