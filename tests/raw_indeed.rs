//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_indeed`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_indeed(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, guest=True): the browser settings come from the SB_* variables and the settings file
            page.goto("https://www.indeed.com/companies/search").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            page.solve_captcha().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            let search_box = "input#company-search";
            if !page
                .locator(search_box)
                .count()
                .await
                .map(|c| c > 0)
                .unwrap_or(false)
            {
                page.solve_captcha().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            }
            if !page
                .locator(search_box)
                .count()
                .await
                .map(|c| c > 0)
                .unwrap_or(false)
            {
                page.solve_captcha().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            }
            if !page
                .locator(search_box)
                .count()
                .await
                .map(|c| c > 0)
                .unwrap_or(false)
            {
                page.solve_captcha().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            }
            let company = "NASA Jet Propulsion Laboratory";
            let attempt: Result<()> = async {
                page.locator(search_box).click().await?;
                Ok(())
            }
            .await;
            if attempt.is_err() {
                page.screenshot().await?;
                let _page_source = page.content().await?;
                let _pdf = page.pdf().await?;
                attempt?;
            }
            tokio::time::sleep(std::time::Duration::from_secs_f64(0.1)).await;
            page.locator(search_box).send_keys(company).await?;
            page.locator("button[type=\"submit\"]").click().await?;
            page.locator(&format!("a:contains(\"{company}\")"))
                .click()
                .await?;
            let name_header = "div[itemprop=\"name\"]";
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            if !page
                .locator(name_header)
                .count()
                .await
                .map(|c| c > 0)
                .unwrap_or(false)
            {
                tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
                page.solve_captcha().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            }
            page.locator(name_header).flash().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            page.locator("h2:contains(\"About the company\")")
                .flash()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            for _step in 0..10 {
                page.scroll(Scroll::By(12.0)).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.14)).await;
            }
            let info = page.locator("[data-testid=\"AboutSection-section\"]");
            let soup = info.text().await?.trim().replace("\n:", ":");
            println!("*** {company}: ***\n{soup}");
            page.screenshot().await?;
            let _page_source = page.content().await?;
            let _pdf = page.pdf().await?;
            Ok(())
        })
        .await
}
