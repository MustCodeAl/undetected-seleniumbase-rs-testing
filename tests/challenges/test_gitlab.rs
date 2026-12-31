use seleniumbase_rs::testing::{SbCdp, rstest, sb_cdp};
use seleniumbase_rs::{Result, tokio};

#[rstest]
#[tokio::test]
async fn test_gitlab(sb_cdp: SbCdp) -> Result<()> {
    sb_cdp
        .run(async |page| {
            page.goto("https://gitlab.com/users/sign_in").await?;
            page.solve_captcha().await?;
            page.locator("#user_login").expect().to_be_visible().await?;
            page.locator("#user_password")
                .expect()
                .to_be_visible()
                .await?;
            Ok(())
        })
        .await
}
