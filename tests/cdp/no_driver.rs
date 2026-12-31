//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test no_driver`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn no_driver(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://example.com").await?;
            let title = page.title().await?;
            println!("{title}");
            if !title.contains("Example Domain") {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected title containing 'Example Domain', got: {title}"
                )));
            }
            let intro = page.locator("p[lang=\"en\"]").text().await?;
            if !intro.contains("documentation examples") {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected Example Domain body copy, got: {intro}"
                )));
            }
            Ok(())
        })
        .await
}
