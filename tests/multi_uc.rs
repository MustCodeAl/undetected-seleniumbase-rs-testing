//! Part of the UC presentation

use seleniumbase_rs::testing::{rstest, sb, Sb};
use seleniumbase_rs::{tokio, Result};

// TODO(source line 8): test 'test_multi_threaded': the cases are not a list written out

#[rstest]
#[tokio::test]
async fn multi_uc(sb: Sb) -> Result<()> {
    sb.run(async |sb| {
        // TODO: no test was found in this file
        Ok(())
    })
    .await
}
