//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_planetmc_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::sb_cdp::{State};
use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_planetmc_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // TODO(source line 5): SeleniumBase CDP method 'get_endpoint_url' needs manual migration
            //     endpoint_url = sb.get_endpoint_url()
            let attempt: Result<()> = async {
                // TODO(source line 8): this `with` block is not translated: its body follows without the context manager
                //     with sync_playwright() as p:
                // TODO(source line 9): `p.chromium` is not translated
                //     browser = p.chromium.connect_over_cdp(endpoint_url)
                // TODO(source line 10): `browser.contexts` is not translated
                //     page = browser.contexts[0].pages[0]
                // TODO(source line 11): `page.goto()` is not translated
                //     page.goto("https://www.planetminecraft.com/account/sign_in/")
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
                // TODO(source line 13): SeleniumBase CDP method 'solve_captcha' needs manual migration
                //     sb.solve_captcha()
                page.locator("input[disabled]").wait_for(State::Absent).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
                Ok(())
            }.await;
            if let Err(e) = &attempt {
                println!("{}", e);
            }
            Ok(())
        })
        .await
}
