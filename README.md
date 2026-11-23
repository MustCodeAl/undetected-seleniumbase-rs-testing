# undetected-seleniumbase-rs-testing

Rust port of the [mdmintz/undetected-testing](https://github.com/mdmintz/undetected-testing) suite, powered by `seleniumbase-rs` UC Mode and Pure CDP Mode.

## Tests Included

- `test_nowsecure`: Validates Cloudflare challenge bypass on `https://nowsecure.nl`.
- `test_turnstile`: Validates Cloudflare Turnstile CAPTCHA solving on `https://seleniumbase.io/apps/turnstile`.
- `test_recaptcha`: Validates Google reCAPTCHA solving on `https://seleniumbase.io/apps/recaptcha`.
- `test_sannysoft`: Validates bot detection scorecards on `https://bot.sannysoft.com`.
- `test_gitlab`: Validates GitLab sign-in Turnstile verification on `https://gitlab.com/users/sign_in`.
- `raw_mfa_login`: Validates MFA automation and stealth input under Turnstile challenge.
- `raw_chatgpt`: Validates navigation and challenge mitigation on anti-bot gated chat services.

## Running Locally

```bash
cargo test
```

For real Chrome execution:
```bash
cargo test -- --nocapture
```

## Running on GitLab CI

This repository is configured with `.gitlab-ci.yml` for GitLab shared Linux runners. On every push or merge request, GitLab CI:
1. Provisions Debian/Ubuntu with Google Chrome Stable and `Xvfb`.
2. Runs the full undetected test suite.
3. Automatically collects screenshots and logs under `latest_logs/` as downloadable pipeline artifacts.
