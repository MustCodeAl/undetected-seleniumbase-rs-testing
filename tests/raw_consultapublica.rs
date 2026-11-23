//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_consultapublica`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_consultapublica(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://consultapublica.tjpb.jus.br/pje/ConsultaPublica/listView.seam";
            page.goto(url).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            // TODO(source line 7): SeleniumBase CDP method 'solve_captcha' needs manual migration
            //     sb.solve_captcha()
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            // TODO(source line 9): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
