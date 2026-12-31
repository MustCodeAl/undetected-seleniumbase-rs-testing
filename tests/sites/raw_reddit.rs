//! Reddit Search / Bypasses reCAPTCHA.

use seleniumbase_rs::sb_cdp::{Scroll, State};
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_reddit(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let search = "reddit+scraper";
            let url = format!("https://www.reddit.com/r/webscraping/search/?q={search}");
            page.goto(&url).await?;
            page.solve_captcha().await?;
            let post_title = "[data-testid=\"post-title\"]";
            page.locator(post_title).wait_for(State::Visible).await?;
            for _step in 0..8 {
                page.scroll(Scroll::By(25.0)).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.2)).await;
            }
            let posts = page.locator(post_title).all_waiting().await?;
            if posts.is_empty() {
                return Err(SeleniumBaseError::assertion_failed(format!(
                    "expected at least one Reddit post for '{search}'"
                )));
            }
            println!("*** Reddit Posts for \"{search}\":");
            for post in &posts {
                let text = post.text().await?;
                println!("* {text}");
            }
            page.screenshot().await?;
            Ok(())
        })
        .await
}
