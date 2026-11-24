//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_ipify`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_ipify(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // TODO(source line 3): the call of `Driver` is not translated
        //     driver = Driver()
        // TODO(source line 4): `driver.get()` is not translated
        //     driver.get("https://api.ipify.org")
        // TODO(source line 5): `driver.page_source` is not translated
        //     print(driver.page_source)
        // TODO(source line 6): `driver.quit()` is not translated
        //     driver.quit()
        Ok(())
    })
    .await
}
