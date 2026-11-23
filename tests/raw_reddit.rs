//! Reddit Search / Bypasses reCAPTCHA.

use seleniumbase_rs::sb_cdp::{State};
use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_reddit(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, use_chromium=True): the browser settings come from the SB_* variables and the settings file
            let search = "reddit+scraper";
            let url = format!("https://www.reddit.com/r/webscraping/search/?q={}", search);
            page.goto(&url).await?;
            // TODO(source line 8): SeleniumBase CDP method 'solve_captcha' needs manual migration
            //     sb.solve_captcha() // Might not be needed
            let post_title = "[data-testid=\"post-title\"]";
            page.locator(post_title).wait_for(State::Visible).await?;
            for i in 0..8 {
                // TODO(source line 12): SeleniumBase CDP method 'scroll_down' needs manual migration
                //     sb.scroll_down(25)
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            }
            let posts = page.locator(post_title).all_waiting().await?;
            println!("{}", format!("*** Reddit Posts for \"{}\":", search));
            for post in &posts {
                let text = post.text().await?;
                println!("{}", format!("* {}", text));
            }
            // TODO(source line 18): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
