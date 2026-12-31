# undetected-seleniumbase-rs-testing

Rust port of the [mdmintz/undetected-testing](https://github.com/mdmintz/undetected-testing) suite using `seleniumbase-rs` UC Mode and Pure CDP Mode.

## Tests Included

- `test_nowsecure`: Checks Cloudflare challenge bypass on `https://nowsecure.nl`. Marked `#[ignore]` by default so shared runner IPs do not fail the default suite.
- `test_turnstile`: Checks Cloudflare Turnstile CAPTCHA handling on `https://seleniumbase.io/apps/turnstile`.
- `test_recaptcha`: Checks Google reCAPTCHA handling on `https://seleniumbase.io/apps/recaptcha`.
- `test_sannysoft`: Checks bot detection scorecards on `https://bot.sannysoft.com`.
- `test_gitlab`: Checks GitLab sign-in Turnstile verification on `https://gitlab.com/users/sign_in`.
- `raw_mfa_login`: Checks MFA automation and stealth input under a Turnstile challenge.
- `raw_chatgpt`: Checks navigation and challenge handling on anti-bot gated chat services.

## Running Locally

Run the offline formatting, compile, clippy, unsloppy, and cargo-deny gate without launching Chrome:

```bash
mise run gate
mise run nextest
```

Run live browser tests with `cargo-nextest`:

```bash
cargo nextest run
```

Stream test output for a specific Chrome test:

```bash
cargo nextest run --test test_turnstile --no-capture
```

`test_nowsecure` is skipped by default via `#[ignore]`. Opt in locally with either `cargo-nextest` or `cargo test`:

```bash
cargo nextest run --test test_nowsecure --run-ignored ignored-only --no-capture
cargo test --test test_nowsecure -- --ignored --nocapture
```

## Running on GitLab CI

`.gitlab-ci.yml` runs on GitLab shared Linux runners for merge requests, default-branch pushes, and `chore/`/`lane/`/`batch/` branches:

1. Verifies formatting, compilation, dependency policy (`cargo-deny` and `cargo-audit`), and `unsloppy` static checks.
2. Provisions Debian with Google Chrome Stable and `Xvfb`.
3. Runs `platform_check`, `raw_ipify`, `test_turnstile`, `test_recaptcha`, `test_sannysoft`, and `test_gitlab`. `test_nowsecure` is skipped by default (`RUN_NOWSECURE=0`); set `RUN_NOWSECURE=1` to run it with `-- --ignored`.
4. Uploads `latest_logs/` and `target/` as pipeline artifacts.
