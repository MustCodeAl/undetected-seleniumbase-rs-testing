//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_cdp_etsy`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_cdp_etsy(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                page.goto("https://www.etsy.com/").await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
                // TODO(source line 7): SeleniumBase CDP method 'solve_captcha' needs manual migration
                //     sb.solve_captcha()
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
                // TODO(source line 9): SeleniumBase CDP method 'is_element_present' needs manual migration
                //     not sb.is_element_present("input[data-id=\"search-query\"]")
                if false {
                    page.goto("https://www.etsy.com/").await?;
                    tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
                    let attempt_2: Result<()> = async {
                        // TODO(source line 13): SeleniumBase CDP method 'solve_captcha' needs manual migration
                        //     sb.solve_captcha()
                        tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
                        Ok(())
                    }.await;
                }
                let search = "FIFA Keychains";
                let required_text = "keychain";
                page.locator("input[data-id=\"search-query\"]").send_keys(&format!("{}\n", search)).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
                // TODO(source line 21): SeleniumBase CDP method 'solve_captcha' needs manual migration
                //     sb.solve_captcha()
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
                for i in 0..15 {
                    // TODO(source line 24): SeleniumBase CDP method 'scroll_down' needs manual migration
                    //     sb.scroll_down(15)
                    tokio::time::sleep(std::time::Duration::from_secs_f64(0.15)).await;
                }
                // TODO(source line 26): SeleniumBase CDP method 'click_if_visible' needs manual migration
                //     sb.click_if_visible('button[aria-label="Ok"]')
                // TODO(source line 27): SeleniumBase CDP method 'get_beautiful_soup' needs manual migration
                //     soup = sb.get_beautiful_soup()
                // TODO(source line 28): `soup.select()` is not translated
                //     items = soup.select("div.v2-listing-card__info")
                let num = 0;
                println!("{}", format!("*** Etsy search for \"{}\":", search));
                println!("{}", format!("    (Results must contain \"{}\")", required_text));
                // TODO(source line 32): 'items' is not defined because its assignment was not converted
                //     for item in items:
                println!("*** {} total items found!", num);
                let folder = "downloaded_files";
                let file_name = "etsy_results.html";
                let file_name_2 = "etsy_results.png";
                let file_name_3 = "etsy_results.pdf";
                // TODO(source line 50): SeleniumBase CDP method 'save_as_html' needs manual migration
                //     sb.save_as_html(file_name, folder)
                // TODO(source line 51): SeleniumBase CDP method 'save_screenshot' needs manual migration
                //     sb.save_screenshot(file_name_2, folder)
                // TODO(source line 52): SeleniumBase CDP method 'save_as_pdf' needs manual migration
                //     sb.save_as_pdf(file_name_3, folder)
                println!("{}", format!("\"./{}/{}\" was saved!", folder, file_name));
                Ok(())
            }.await;
            if let Err(e) = &attempt {
                println!("{}", e);
            }
            Ok(())
        })
        .await
}
