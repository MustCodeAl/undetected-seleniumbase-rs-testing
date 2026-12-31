//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_consultapublica`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_consultapublica(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://consultapublica.tjpb.jus.br/pje/ConsultaPublica/listView.seam";
            page.goto(url).await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(3.0)).await;
            let title = page.title().await?;
            let lower_title = title.to_ascii_lowercase();
            if title.trim().is_empty()
                || lower_title.contains("just a moment")
                || lower_title.contains("attention required")
            {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "consultapublica stayed on an empty or challenge page: {title}"
                )));
            }
            page.locator("form").expect().to_be_visible().await?;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
