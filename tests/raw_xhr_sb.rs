//! CDP.network.ResponseReceived with CDP.network.ResourceType.XHR.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

// TODO(source line 18): the function 'listenXHR' needs manual migration
// TODO(source line 28): the function 'receiveXHR' needs manual migration
// TODO(source line 14): this statement outside a test is not converted

#[rstest]
#[tokio::test]
async fn raw_xhr_sb(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en"): the browser settings come from the SB_* variables and the settings file
            let mut xhr_requests: Vec<String> = Vec::new();
            // TODO(source line 10): None has no Rust equal here
            //     last_xhr_request = None
            // TODO(source line 11): `colorama.Fore` is not translated
            //     c1 = colorama.Fore.BLUE + colorama.Back.LIGHTYELLOW_EX
            // TODO(source line 12): `colorama.Fore` is not translated
            //     c2 = colorama.Fore.BLUE + colorama.Back.LIGHTGREEN_EX
            // TODO(source line 13): `colorama.Style` is not translated
            //     cr = colorama.Style.RESET_ALL
            // Get AJAX requests
            // Wait at least 2 seconds after last XHR request for more
            // Loop through gathered requests and get response body
            page.goto("about:blank").await?;
            // TODO(source line 61): `sb.cdp` has no Rust equal
            //     tab = sb.cdp.page
            // TODO(source line 62): the call of `listenXHR` is not translated
            //     listenXHR(tab)
            // Change url to something that makes ajax requests
            page.goto("https://learn.microsoft.com/en-us/").await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.0)).await;
            for i in 0..10 {
                // TODO(source line 68): SeleniumBase CDP method 'scroll_down' needs manual migration
                //     sb.cdp.scroll_down(8)
            }
            // TODO(source line 70): SeleniumBase CDP method 'get_event_loop' needs manual migration
            //     loop = sb.cdp.get_event_loop()
            // TODO(source line 71): `loop.run_until_complete()` is not translated
            //     xhr_responses = loop.run_until_complete(receiveXHR(tab, xhr_requests))
            // TODO(source line 72): 'xhr_responses' is not defined because its assignment was not converted
            //     for response in xhr_responses:
            Ok(())
        })
        .await
}
