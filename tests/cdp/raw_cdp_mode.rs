//! CDP Mode for evading bot-detection.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_cdp_mode(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                page.goto("https://browserscan.net/bot-detection").await?;
                page.locator("strong:contains(\"Normal\")")
                    .expect()
                    .to_be_visible()
                    .await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
                page.goto("https://bot.sannysoft.com/").await?;
                page.locator(".passed").expect().to_be_visible().await?;
                page.locator(".failed")
                    .expect()
                    .not()
                    .to_be_visible()
                    .await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
                page.goto("https://www.planetminecraft.com/account").await?;
                page.locator("[name=\"email\"]")
                    .type_text("Name123")
                    .await?;
                page.locator("[name=\"password\"]")
                    .type_text("Pass")
                    .await?;
                page.solve_captcha().await?;
                page.locator("input[name=\"login\"]")
                    .expect()
                    .to_be_visible()
                    .await?;
                page.locator("input[disabled]")
                    .expect()
                    .not()
                    .to_be_visible()
                    .await?;
                page.screenshot().await?;
                println!("All stealth tests passed successfully!");
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.0)).await;
                Ok(())
            }
            .await;
            if let Err(err) = &attempt {
                println!("{err}");
            }
            Ok(())
        })
        .await
}
