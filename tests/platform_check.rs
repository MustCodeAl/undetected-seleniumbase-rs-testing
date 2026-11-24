//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test platform_check`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window. A comment marks each statement it could not convert.

use seleniumbase_rs::testing::{Sb, rstest, sb};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn platform_check(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // TODO(source line 3): unsupported Selenium statement at line 3: print("platform.system()")
        // TODO(source line 4): unsupported Selenium statement at line 4: print(platform.system())
        // TODO(source line 5): unsupported Selenium statement at line 5: print("platform.machine()")
        // TODO(source line 6): unsupported Selenium statement at line 6: print(platform.machine())
        // TODO(source line 7): unsupported Selenium statement at line 7: print("platform.processor()")
        // TODO(source line 8): unsupported Selenium statement at line 8: print(platform.processor())
        Ok(())
    })
    .await
}
