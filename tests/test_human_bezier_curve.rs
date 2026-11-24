//! Unique test for seleniumbase-rs: Humanized Bézier curve pointer paths and neuromuscular keystroke intervals.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_human_bezier_curve(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://seleniumbase.io/apps/turnstile").await?;

            // Human-like sub-pixel mouse movement and click
            page.human_click("#app").await?;

            Ok(())
        })
        .await
}
