//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test uc_cdp_events`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{rstest, sb, Sb};
use seleniumbase_rs::{tokio, Result};

// TODO(source line 7): the helper method 'add_cdp_listener' needs manual migration
// TODO(source line 15): the helper method 'verify_success' needs manual migration

#[rstest]
#[tokio::test]
async fn uc_cdp_events(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // TODO(source line 20): `self.undetectable` has no Rust equal
        //     not self.undetectable and self.uc_cdp_events
        if false {
            // TODO(source line 21): the argument 'undetectable' is not supported
            //     self.get_new_driver(undetectable=True, uc_cdp_events=True)
        }
        // TODO(source line 22): `self.driver` has no Rust equal
        //     self.driver.uc_open_with_tab("https://nowsecure.nl/#relax")
        // TODO(source line 23): SeleniumBase method 'verify_success' needs manual migration
        //     self.verify_success()
        // TODO(source line 24): SeleniumBase method 'add_cdp_listener' needs manual migration
        //     self.add_cdp_listener()
        sb.refresh().await?;
        sb.sleep(1.0).await;
        Ok(())
    })
    .await
}
