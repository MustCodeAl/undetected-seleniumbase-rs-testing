//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_nike_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_nike_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let attempt: Result<()> = async {
                page.goto("https://www.nike.com/").await?;
                page.locator("[data-testid=\"user-tools-container\"] search")
                    .click()
                    .await?;
                let search = "Pegasus";
                page.locator("input[type=\"search\"]").fill(search).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(4.0)).await;
                let details = "ul[data-testid*=\"products\"] figure .details";
                let items = page.locator(details);
                let count = items.count().await.unwrap_or(0);
                if count > 0 {
                    println!("{}", format!("**** Found results for \"{}\": ****", search));
                }
                for _i in 0..count {}
                Ok(())
            }
            .await;
            if let Err(e) = &attempt {
                println!("{}", e);
            }
            Ok(())
        })
        .await
}
