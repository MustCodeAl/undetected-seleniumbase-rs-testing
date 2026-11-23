//! Using CDP.network.RequestWillBeSent and CDP.network.ResponseReceived.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

// TODO(source line 14): the function 'send_handler' needs manual migration
// TODO(source line 23): the function 'receive_handler' needs manual migration
// TODO(source line 10): this statement outside a test is not converted

#[rstest]
#[tokio::test]
async fn raw_res_nike(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en", pls="none"): the browser settings come from the SB_* variables and the settings file
            // TODO(source line 7): `colorama.Fore` is not translated
            //     c1 = colorama.Fore.BLUE + colorama.Back.LIGHTYELLOW_EX
            // TODO(source line 8): `colorama.Fore` is not translated
            //     c2 = colorama.Fore.BLUE + colorama.Back.LIGHTGREEN_EX
            // TODO(source line 9): `colorama.Style` is not translated
            //     cr = colorama.Style.RESET_ALL
            page.goto("https://www.nike.com/").await?;
            // TODO(source line 31): SeleniumBase CDP method 'add_handler' needs manual migration
            //     sb.add_handler(mycdp.network.RequestWillBeSent, send_handler)
            // TODO(source line 32): SeleniumBase CDP method 'add_handler' needs manual migration
            //     sb.add_handler(mycdp.network.ResponseReceived, receive_handler)
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            page.locator("[data-testid=\"user-tools-container\"] search").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
            let search = "Nike Air Force 1";
            page.locator("input[type=\"search\"]").send_keys(search).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(4.0)).await;
            let elements = page.locator("ul[data-testid*=\"products\"] figure .details").all_waiting().await?;
            if !elements.is_empty() {
                println!("{}", format!("**** Found results for \"{}\": ****", search));
            }
            for element in &elements {
                let text = element.text().await?;
                println!("{}", format!("* {}", text));
            }
            // TODO(source line 44): SeleniumBase CDP method 'save_screenshot_to_logs' needs manual migration
            //     sb.save_screenshot_to_logs()
            Ok(())
        })
        .await
}
