//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_cdp_etsy`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_cdp_etsy(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                page.goto("https://www.etsy.com/").await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
                page.solve_captcha().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
                let search_box = "input[data-id=\"search-query\"]";
                if !page
                    .locator(search_box)
                    .count()
                    .await
                    .is_ok_and(|count| count > 0)
                {
                    page.goto("https://www.etsy.com/").await?;
                    tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
                    page.solve_captcha().await?;
                    tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
                }
                let search = "FIFA Keychains";
                let required_text = "keychain";
                page.locator(search_box)
                    .send_keys(&format!("{search}\n"))
                    .await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.5)).await;
                page.solve_captcha().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
                for _step in 0..15 {
                    page.scroll(Scroll::By(15.0)).await?;
                    tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.15)).await;
                }
                page.locator("button[aria-label=\"Ok\"]")
                    .click_if_visible()
                    .await?;
                let items = page.locator("div.v2-listing-card__info").all().await?;
                let num = items.len();
                println!("*** Etsy search for \"{search}\":");
                println!("    (Results must contain \"{required_text}\")");
                let mut matched = 0_usize;
                for item in &items {
                    let text = item.text().await?;
                    if text.to_lowercase().contains(required_text) {
                        matched += 1;
                        println!("* {text}");
                    }
                }
                println!("*** {num} total items found ({matched} matching)!");
                if matched == 0 {
                    return Err(SeleniumBaseError::assertion_failed(format!(
                        "expected at least one Etsy result containing '{required_text}', found {num} total items"
                    )));
                }
                let folder = "downloaded_files";
                std::fs::create_dir_all(folder)?;
                let file_name = "etsy_results.html";
                let file_name_2 = "etsy_results.png";
                let file_name_3 = "etsy_results.pdf";
                std::fs::write(
                    std::path::Path::new(folder).join(file_name),
                    page.content().await?,
                )?;
                std::fs::write(
                    std::path::Path::new(folder).join(file_name_2),
                    page.screenshot().await?,
                )?;
                std::fs::write(
                    std::path::Path::new(folder).join(file_name_3),
                    page.pdf().await?,
                )?;
                println!("\"./{folder}/{file_name}\" was saved!");
                Ok(())
            }
            .await;
            attempt
        })
        .await
}
