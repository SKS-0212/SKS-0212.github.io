# Listing a game on the portfolio

A game appears on the portfolio automatically once its repository meets all of these:

1. The repository is public, is not a fork and is detected by GitHub as Rust.
2. It has the topic `rustfolio-game` (repository page, gear icon next to About).
3. It has a `Cargo.toml` and a `README.md` at the root.

Then the portfolio shows:

- **Playable:** if GitHub Pages is enabled for the game repository (Settings, Pages, Source: GitHub Actions), the game page embeds `https://<username>.github.io/<repo>/`.
- **Downloadable:** if the repository has a published (non draft) release, every asset becomes a download. Asset names containing `windows`, `linux` or `macos` are labelled by platform.

## One time setup per game

1. Copy `.github/workflows/publish.yml` from this folder into the game repository.
2. Add the topic `rustfolio-game`.
3. In Settings, Pages, set Source to GitHub Actions.
4. Optional, for instant updates: create a fine grained personal access token with write access to **Contents** on the portfolio repository, and save it as the secret `PORTFOLIO_DISPATCH_TOKEN` in the game repository. Without it, the portfolio refreshes every 6 hours.

## Every release

- Push to `main`: the browser version is rebuilt and published.
- Push a tag such as `v0.1.0`: Windows, Linux and macOS downloads are built and attached to a release.

The workflow was written without being run against a real game repository. Expect to adjust build steps for your game, especially system libraries on Linux and the web loader for non macroquad engines.
