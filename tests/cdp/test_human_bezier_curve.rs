//! Unique test for seleniumbase-rs: Humanized Bézier curve pointer paths and neuromuscular keystroke intervals.

use seleniumbase_rs::sb_cdp::human::behavior::Behavior;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_human_bezier_curve(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://seleniumbase.io/apps/turnstile").await?;

            // Human-like sub-pixel mouse movement and click
            let person = page.human(Behavior::default());
            person.click(&page.locator("div.turnstile")).await?;

            Ok(())
        })
        .await
}
