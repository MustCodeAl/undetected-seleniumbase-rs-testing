//! Converted from Python by `sbrs import-python`. Run it with `cargo test --test raw_seatgeek_sync`
//! when this file is in your crate's `tests/` folder; `SB_HEADLESS=true` runs it
//! without a window.

use seleniumbase_rs::sb_cdp::State;
use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn raw_seatgeek_sync(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://seatgeek.com/").await?;
            let attempt: Result<()> = async {
                let input_field = "input[name=\"search\"]";
                page.locator(input_field).wait_for(State::Visible).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.6)).await;
                let query = "Jerry Seinfeld";
                page.locator(input_field).send_keys(query).await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(1.6)).await;
                page.locator("li#active-result-item").click().await?;
                tokio::time::sleep(std::time::Duration::from_secs_f64(4.2)).await;
                println!("{}", format!("*** SeatGeek Search for \"{}\":", query));
                let items = page.locator("[data-testid=\"listing-item\"]");
                let count = items.count().await.unwrap_or(0);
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
