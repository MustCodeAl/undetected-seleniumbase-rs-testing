//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_indeed`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_indeed(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, guest=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.indeed.com/companies/search").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            // TODO(source line 7): SeleniumBase CDP method 'solve_captcha' needs manual migration
            //     sb.solve_captcha()
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            let search_box = "input#company-search";
            // TODO(source line 10): SeleniumBase CDP method 'is_element_present' needs manual migration
            //     not sb.is_element_present(search_box)
            if false {
                // TODO(source line 11): SeleniumBase CDP method 'solve_captcha' needs manual migration
                //     sb.solve_captcha()
                tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            }
            // TODO(source line 13): SeleniumBase CDP method 'is_element_present' needs manual migration
            //     not sb.is_element_present(search_box)
            if false {
                // TODO(source line 14): SeleniumBase CDP method 'uc_gui_click_captcha' needs manual migration
                //     sb.uc_gui_click_captcha()
                tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            }
            // TODO(source line 16): SeleniumBase CDP method 'is_element_present' needs manual migration
            //     not sb.is_element_present(search_box)
            if false {
                // TODO(source line 17): SeleniumBase CDP method 'uc_gui_handle_captcha' needs manual migration
                //     sb.uc_gui_handle_captcha()
                tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            }
            let company = "NASA Jet Propulsion Laboratory";
            let attempt: Result<()> = async {
                page.locator(search_box).click().await?;
                Ok(())
            }.await;
            if attempt.is_err() {
                // TODO(source line 23): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
                //     sb.save_screenshot_to_logs()
                // TODO(source line 24): SeleniumBase CDP method 'save_page_source_to_logs' needs manual migration
                //     sb.save_page_source_to_logs()
                // TODO(source line 25): SeleniumBase CDP method 'save_as_pdf_to_logs' needs manual migration
                //     sb.save_as_pdf_to_logs()
                // TODO(source line 26): `raise` is not translated
                //     raise
            }
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.1)).await;
            page.locator(search_box).send_keys(company).await?;
            page.locator("button[type=\"submit\"]").click().await?;
            page.locator(&format!("a:contains(\"{}\")", company)).click().await?;
            let name_header = "div[itemprop=\"name\"]";
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 33): SeleniumBase CDP method 'is_element_present' needs manual migration
            //     not sb.is_element_present(name_header)
            if false {
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
                // TODO(source line 35): SeleniumBase CDP method 'solve_captcha' needs manual migration
                //     sb.solve_captcha()
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            }
            page.locator(name_header).flash().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("h2:contains(\"About the company\")").flash().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            for i in 0..10 {
                // TODO(source line 42): SeleniumBase CDP method 'scroll_down' needs manual migration
                //     sb.scroll_down(12)
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.14)).await;
            }
            let info = page.locator("[data-testid=\"AboutSection-section\"]");
            // TODO(source line 45): SeleniumBase CDP method 'get_beautiful_soup' needs manual migration
            //     soup = sb.get_beautiful_soup(info.get_html()).get_text("\n").strip()
            // TODO(source line 46): `soup.replace()` is not translated
            //     print("*** %s: ***\n%s" % (company, soup.replace("\n:", ":")))
            // TODO(source line 47): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            // TODO(source line 48): SeleniumBase CDP method 'save_page_source_to_logs' needs manual migration
            //     sb.save_page_source_to_logs()
            // TODO(source line 49): SeleniumBase CDP method 'save_as_pdf_to_logs' needs manual migration
            //     sb.save_as_pdf_to_logs()
            Ok(())
        })
        .await
}
