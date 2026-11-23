//! Example of using CDP Mode without WebDriver

use seleniumbase_rs::testing::{rstest, sb_cdp, SbCdp};
use seleniumbase_rs::{tokio, Result};

#[rstest]
#[tokio::test]
async fn raw_cdp(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            let url = "https://www.priceline.com/";
            tokio::time::sleep(std::time::Duration::from_secs_f64(2.5)).await;
            // TODO(source line 12): SeleniumBase CDP method 'internalize_links' needs manual migration
            //     sb.internalize_links() // Don't open links in a new tab
            page.locator("#link_header_nav_experiences").click().await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.5)).await;
            // TODO(source line 15): SeleniumBase CDP method 'remove_elements' needs manual migration
            //     sb.remove_elements("msm-cookie-banner")
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.5)).await;
            let location = "Amsterdam";
            let where_to = "div[data-automation*=\"experiences\"] input";
            let button = "button[data-automation*=\"experiences-search\"]";
            // TODO(source line 20): SeleniumBase CDP method 'wait_for_text' needs manual migration
            //     sb.wait_for_text("Where to?")
            // TODO(source line 21): SeleniumBase CDP method 'gui_click_element' needs manual migration
            //     sb.gui_click_element(where_to)
            page.locator(where_to).send_keys(location).await?;
            tokio::time::sleep(std::time::Duration::from_secs_f64(1.0)).await;
            // TODO(source line 24): SeleniumBase CDP method 'gui_click_element' needs manual migration
            //     sb.gui_click_element(button)
            tokio::time::sleep(std::time::Duration::from_secs_f64(3.0)).await;
            // TODO(source line 26): SeleniumBase CDP method 'get_title' needs manual migration
            //     print(sb.get_title())
            println!("************");
            for i in 0..8 {
                // TODO(source line 29): SeleniumBase CDP method 'scroll_down' needs manual migration
                //     sb.scroll_down(50)
                tokio::time::sleep(std::time::Duration::from_secs_f64(0.2)).await;
            }
            let cards = page.locator("span[data-automation*=\"product-list-card\"]").all_waiting().await?;
            for card in &cards {
                let text = card.text().await?;
                println!("{}", format!("* {}", text));
            }
            // TODO(source line 34): `sb.driver` has no Rust equal
            //     sb.driver.stop()
            Ok(())
        })
        .await
}
