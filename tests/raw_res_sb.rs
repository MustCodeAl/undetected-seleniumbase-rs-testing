//! Using CDP.network.RequestWillBeSent and CDP.network.ResponseReceived.

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

// TODO(source line 14): the function 'send_handler' needs manual migration
// TODO(source line 23): the function 'receive_handler' needs manual migration
// TODO(source line 10): this statement outside a test is not converted

#[rstest]
#[tokio::test]
async fn raw_res_sb(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            // SB(uc=True, test=True, locale="en"): the browser settings come from the SB_* variables and the settings file
            // TODO(source line 7): `colorama.Fore` is not translated
            //     c1 = colorama.Fore.BLUE + colorama.Back.LIGHTYELLOW_EX
            // TODO(source line 8): `colorama.Fore` is not translated
            //     c2 = colorama.Fore.BLUE + colorama.Back.LIGHTGREEN_EX
            // TODO(source line 9): `colorama.Style` is not translated
            //     cr = colorama.Style.RESET_ALL
            page.goto("about:blank").await?;
            // TODO(source line 30): SeleniumBase CDP method 'add_handler' needs manual migration
            //     sb.add_handler(mycdp.network.RequestWillBeSent, send_handler)
            // TODO(source line 31): SeleniumBase CDP method 'add_handler' needs manual migration
            //     sb.add_handler(mycdp.network.ResponseReceived, receive_handler)
            let url = "https://seleniumbase.io/apps/calculator";
            page.goto(url).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            Ok(())
        })
        .await
}
