//! Bypass bot-detection to view SocialBlade ranks for YouTube

use seleniumbase_rs::sb_cdp::Scroll;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_socialblade(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, ad_block=True, pls="none"): the browser settings come from the SB_* variables and the settings file
            page.goto("https://socialblade.com/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
            if !page
                .locator("input[placeholder*=\"Search\"]")
                .count()
                .await
                .map(|c| c > 0)
                .unwrap_or(false)
            {
                page.solve_captcha().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
            }
            let channel_name = "michaelmintz";
            let channel_title = "Michael Mintz";
            page.locator("input[placeholder*=\"Search\"]")
                .send_keys(channel_name)
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            page.locator(&format!("a:contains(\"{}\")", channel_title))
                .click()
                .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            page.evaluate(
                "document.querySelectorAll('#lngtd-top-sticky').forEach(el => el.remove())",
            )
            .await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
            let name = page.locator("h3").text().await?;
            let ch_name = name.split(' ').last().unwrap_or_default();
            let display_name = name.split(" @").next().unwrap_or(&name);
            let link = format!("https://www.youtube.com/{}", ch_name);
            println!(
                "{}",
                format!(
                    "********** SocialBlade Stats for {}: **********",
                    display_name
                )
            );
            println!("{}", format!(">>> (Link: {}) <<<", link));
            let text = page.locator("[class*=\"grid lg:hidden\"]").text().await?;
            println!("{}", text);
            println!("********** SocialBlade Ranks: **********");
            let text_2 = page.locator("[class*=\"gap-3 flex-1\"]").text().await?;
            println!("{}", text_2);
            for _i in 0..17 {
                page.scroll(Scroll::By(6.0)).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.1)).await;
            }
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            page.screenshot().await?;
            Ok(())
        })
        .await
}
