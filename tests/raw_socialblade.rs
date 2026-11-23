//! Bypass bot-detection to view SocialBlade ranks for YouTube

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_socialblade(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, ad_block=True, pls="none"): the browser settings come from the SB_* variables and the settings file
            page.goto("https://socialblade.com/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
            // TODO(source line 8): SeleniumBase CDP method 'is_element_visible' needs manual migration
            //     not sb.is_element_visible("input[placeholder*=\"Search\"]")
            if false {
                // TODO(source line 9): SeleniumBase CDP method 'solve_captcha' needs manual migration
                //     sb.solve_captcha()
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.5)).await;
            }
            let channel_name = "michaelmintz";
            let channel_title = "Michael Mintz";
            page.locator("input[placeholder*=\"Search\"]").send_keys(channel_name).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            page.locator(&format!("a:contains(\"{}\")", channel_title)).click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            // TODO(source line 17): SeleniumBase CDP method 'remove_elements' needs manual migration
            //     sb.remove_elements("#lngtd-top-sticky")
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
            let name = page.locator("h3").text().await?;
            // TODO(source line 20): the string method `.split()` is not translated
            //     ch_name = name.split(" ")[-1]
            // TODO(source line 21): the string method `.split()` is not translated
            //     name = name.split(" @")[0]
            // TODO(source line 22): 'ch_name' is not defined because its assignment was not converted
            //     link = "https://www.youtube.com/%s" % ch_name
            println!("{}", format!("********** SocialBlade Stats for {}: **********", name));
            // TODO(source line 24): 'link' is not defined because its assignment was not converted
            //     print(">>> (Link: %s) <<<" % link)
            let text = page.locator("[class*=\"grid lg:hidden\"]").text().await?;
            println!("{}", text);
            println!("********** SocialBlade Ranks: **********");
            let text_2 = page.locator("[class*=\"gap-3 flex-1\"]").text().await?;
            println!("{}", text_2);
            for i in 0..17 {
                // TODO(source line 29): SeleniumBase CDP method 'scroll_down' needs manual migration
                //     sb.scroll_down(6)
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.1)).await;
            }
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            // TODO(source line 32): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
