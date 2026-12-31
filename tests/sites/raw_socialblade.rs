//! Bypass bot-detection to view SocialBlade ranks for YouTube

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, SeleniumBaseError, tokio};

#[rstest]
#[tokio::test]
async fn raw_socialblade(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://socialblade.com/").await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.5)).await;
            if !page
                .locator("input[placeholder*=\"Search\"]")
                .count()
                .await
                .is_ok_and(|c| c > 0)
            {
                page.solve_captcha().await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.5)).await;
            }
            let channel_name = "michaelmintz";
            let channel_title = "Michael Mintz";
            page.locator("input[placeholder*=\"Search\"]")
                .send_keys(channel_name)
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            page.locator(format!("a:contains(\"{channel_title}\")"))
                .click()
                .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            page.evaluate(
                "document.querySelectorAll('#lngtd-top-sticky').forEach(el => el.remove())",
            )
            .await?;
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(1.5)).await;
            let name = page.locator("h3").text().await?;
            if name.trim().is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected non-empty SocialBlade channel heading",
                ));
            }
            let ch_name = name.split(' ').next_back().unwrap_or_default();
            let display_name = name.split(" @").next().unwrap_or(&name);
            let link = format!("https://www.youtube.com/{ch_name}");
            println!("********** SocialBlade Stats for {display_name}: **********");
            println!(">>> (Link: {link}) <<<");
            let text = page.locator("[class*=\"grid lg:hidden\"]").text().await?;
            if text.trim().is_empty() {
                return Err(SeleniumBaseError::assertion_failed(
                    "expected non-empty SocialBlade stats text",
                ));
            }
            println!("{text}");
            println!("********** SocialBlade Ranks: **********");
            let text_2 = page.locator("[class*=\"gap-3 flex-1\"]").text().await?;
            println!("{text_2}");
            for _i in 0..17 {
                page.scroll(Scroll::By(6.0)).await?;
                tokio::time::sleep(tokio::time::Duration::from_secs_f64(0.1)).await;
            }
            tokio::time::sleep(tokio::time::Duration::from_secs_f64(2.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
