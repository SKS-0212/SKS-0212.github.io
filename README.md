# Rustfolio

A Rust static site generator that turns a TOML profile and your GitHub repositories into a personal portfolio with a cyberpunk game archive look. Games can be played in the browser and downloaded, and every project gets a live animated preview.

**Version:** 0.2.0
**Live portfolio:** https://sks-0212.github.io
**Source repository:** https://github.com/SKS-0212/SKS-0212.github.io

Rustfolio builds the site from `rustfolio.toml`, local Rust projects, and public Rust repositories found through the GitHub API. It writes a deployable `dist/` folder with a homepage, a page for every project, legal pages, and a 404 page.

## Features

### Content and discovery

- **GitHub discovery:** finds public, non-fork Rust repositories for a configured GitHub account.
- **Local projects:** reads `Cargo.toml` and `README.md` from configured folders.
- **Project merging:** local projects win when two names turn into the same page address.
- **README metadata:** optional YAML frontmatter for category, technologies, lessons, mistakes, and the preview animation.
- **Profile:** name, headline, bio, location, links, grouped skills, experience with bullet points, and a public email address, all from TOML.

### Games

- **Play in the browser:** a repository with the topic `rustfolio-game` and GitHub Pages turned on gets a Play button. The game opens in a sandboxed frame inside the project page and the screen grows when it starts.
- **Downloads:** the latest published release becomes a download table with platform, file name, and size.
- **Controller animation:** game projects show a line drawn controller that presses a button and types the project name. It appears in the homepage hover card, inline in the list on touch screens, and on the game page next to the Play button.
- **Release template:** `templates/game-repo/` has a GitHub Actions workflow and setup notes for game repositories.

### Site

- **Pages:** homepage, project pages, privacy, terms, and a branded 404.
- **Homepage:** a hero, a scrolling ticker, giant project titles with a live preview that follows the cursor, experience, about with grouped skills, a contact section, and a closing quote after each section.
- **Project page:** a launcher style layout with a library of all projects, a banner, stats, what was learned and what broke, downloads, and the README as dev notes.
- **Live previews:** three canvas animations (`game`, `system`, `backend`) chosen from the category, the name, or a README override.
- **Contact:** a form that opens a draft in the visitor's email app, with Gmail, Outlook, and copy options when no email app is installed. The address is assembled by a script so it is not plain text in the page source.
- **Themes:** dark by default with a light theme, saved in the browser.
- **Accessibility and motion:** a skip link, visible focus, and reduced motion support. Animations show a still frame when reduced motion is on.
- **Static and light:** plain CSS and JavaScript, no frontend build step.

### Publishing

- **Safer writes:** output is staged first, then swapped in, with a backup and a rollback attempt if publishing fails.
- **Automatic deploys:** GitHub Actions builds and publishes to GitHub Pages on every push, every 6 hours, and when a game repository sends an update event.

## Tech stack

- **Language:** Rust (edition 2024)
- **HTTP:** `reqwest` with the blocking client and rustls
- **Config and metadata:** `toml`, `serde`, `serde_json`, `serde_yaml_ng`
- **Markdown:** `pulldown-cmark`
- **GitHub content:** `base64`
- **Tests:** `tempfile`
- **Frontend:** static HTML, CSS, and JavaScript. Fonts come from Google Fonts (Geist and Geist Mono) and icons from jsDelivr (Phosphor).
- **Hosting:** GitHub Pages

## Getting started

### Prerequisites

- A current stable Rust toolchain
- Git
- Internet access, because GitHub discovery is on by default

### Clone and run

```bash
git clone https://github.com/SKS-0212/SKS-0212.github.io.git
cd SKS-0212.github.io
cargo test
cargo run --release
```

The site is written to `dist/`. Serve that folder with any static file server to preview it.

### GitHub rate limit

Without a token, GitHub allows 60 API requests an hour, and a few builds in a row can use them all. The build reads the `GITHUB_TOKEN` environment variable when it is set and sends it only to `api.github.com`. A fine grained token with read access to public repositories and no extra permissions is enough.

```powershell
$env:GITHUB_TOKEN = "your token"
cargo run
```

The deploy workflow already passes the token that GitHub Actions provides.

## Configuration

Edit `rustfolio.toml` in the repository root:

```toml
# Local projects are optional. Use paths available on the build machine.
projects = []

[profile]
name = "Sachin Kumar Singh"
headline = "Software Engineer at Medoc Health IT | Rust & Systems Programming"
bio = "Software engineer building reliable applications and exploring systems programming with Rust."
location = "India"
email = "you@example.com"          # optional, enables the contact section

[github]
username = "SKS-0212"

[[profile.links]]
label = "GitHub"
url = "https://github.com/SKS-0212"

[[profile.skill_groups]]           # optional, shown instead of a flat skills list
name = "Programming languages"
items = ["Rust", "Java", "Dart", "SQL"]

[[experience]]                      # optional, enables the experience section
company = "Medoc Health IT Pvt Ltd"
role = "Software Engineer I"
start = "Feb 2025"                  # leave out `end` for a current role
description = "One line about the role."
highlights = [
    "A short bullet point.",
    "Another bullet point.",
]
```

A flat `skills = ["Rust", "Flutter"]` list under `[profile]` still works when no groups are set. The navigation links (Projects, Experience, About, Contact) are created from the sections you have content for.

To include a local project, add its folder to `projects`:

```toml
projects = ["../hexview", "../rsh"]
```

> **CI note:** relative local paths must exist on the GitHub Actions runner. If they are not checked out by the workflow, use `projects = []` and rely on GitHub discovery.

## Project README metadata

A project README can start with YAML frontmatter:

```markdown
---
category: Systems Programming
technologies:
  - Rust
  - CLI
learned:
  - How bytes move from a file into memory
broke:
  - Non printable bytes broke the ASCII column
preview: system   # game, system or backend
---

# hexview

A streaming hex dump utility written in Rust.
```

| Field | What it does |
|---|---|
| `category` | Shown as a stat and used to choose the preview |
| `technologies` | Shown as "Built with". Used for local projects only |
| `learned` | The "What I learned" list on the project page |
| `broke` | The "What broke" list on the project page |
| `preview` | Forces the preview animation: `game`, `system`, or `backend` |
| `featured` | Read but not shown yet |

Rules to remember:

- The file must start with `---` on the very first line, and the frontmatter ends at the next `---`.
- Invalid YAML gives a build warning and the project is skipped.
- A README without frontmatter still works and the fields above are simply empty.
- Cargo workspaces are not supported. The repository root needs a real `[package]` with a plain `version`.

## Game projects

A desktop program that is not a game gets the same download table, without a Play button, when its repository has the topic `rustfolio-app` and a published release.

A game gets a Play button and downloads when its GitHub repository follows these steps:

1. Add the topic `rustfolio-game`.
2. Turn on GitHub Pages (Settings, Pages, Source: GitHub Actions). The portfolio embeds `https://<username>.github.io/<repository>/`.
3. Publish a release with files named after the platform, for example `pong-windows.zip`, `pong-linux.zip`, and `pong-macos.zip`.

The workflow in `templates/game-repo/.github/workflows/publish.yml` builds the browser version on every push to `main` and the desktop zips on every tag that starts with `v`. See `templates/game-repo/README.md` for setup. The workflow was written for macroquad games and has not been run against every engine.

Games run in a frame without access to cookies or browser storage, so do not depend on them.

## Project structure

```text
rustfolio/
├── .github/workflows/deploy.yml   # GitHub Pages workflow
├── assets/                        # CSS, JavaScript, live previews, favicon
├── src/
│   ├── config/                    # TOML configuration models and loading
│   ├── model/                     # Portfolio, project, game, and profile models
│   ├── scanner/                   # Cargo and README parsing
│   ├── github/                    # GitHub API client, releases, decoding
│   ├── service/                   # Project loading, discovery, merging
│   ├── generator/                 # Page rendering, paths, writing
│   │   └── html/                  # Homepage sections, project page, games, contact
│   └── main.rs                    # Application entry point
├── templates/game-repo/           # Workflow and notes for game repositories
├── rustfolio.toml                 # Portfolio configuration
├── Cargo.toml
└── Cargo.lock
```

`dist/` and `target/` are generated folders and should not be committed.

## How it works

```text
rustfolio.toml ───────────────┐
                              │
Local Cargo.toml + README ────┼──> Project loading and merging
                              │               │
GitHub API: repos, files,     │               v
topics, Pages, releases ──────┘        Portfolio model
                                              │
                                              v
                                       HTML generation
                                              │
                                              v
                                       Staging folder
                                              │
                                              v
                                        dist/ + assets
                                              │
                                              v
                                         GitHub Pages
```

Project names become URL safe page addresses. The writer prepares the new site in a staging folder before replacing the old output. This improves recoverability but is not a fully atomic or crash proof deployment.

## Testing

Run the offline test suite:

```bash
cargo test
```

Check formatting:

```bash
cargo fmt --check
```

Some tests call the live GitHub API and are marked `#[ignore]`. Run them explicitly with:

```bash
cargo test -- --ignored
```

The tests cover parsing, project discovery, release handling, preview selection, HTML generation, escaping, and output writing.

## Deploying to GitHub Pages

The repository includes `.github/workflows/deploy.yml`.

1. Push the project to the `main` branch of `SKS-0212/SKS-0212.github.io`.
2. In Settings, Pages, set Source to GitHub Actions.
3. The workflow runs the tests, builds the site with `cargo run --locked --release`, uploads `dist/`, and deploys it.

It also runs every 6 hours so new games and releases appear without a push, and when a repository sends a `game-updated` event. Check the Actions tab for the status.

> The site address is a deployment target, not proof that the site is live. If a run fails, read its logs and make sure `rustfolio.toml` does not point at folders that do not exist on the runner.

## Current scope and limitations

- Discovery targets public, non-fork repositories that GitHub identifies as Rust.
- Repositories without a root `Cargo.toml` and `README.md`, including Cargo workspaces, are skipped with a build warning.
- `technologies` is read for local projects only, and `featured` is not shown yet.
- The contact form cannot send email by itself. It opens the visitor's email app or a web mail draft.
- Fonts and icons load from Google Fonts and jsDelivr. The privacy page says so.
- Text on the site cannot be selected, except form fields, the email address, and code blocks.
- GitHub rate limits can stop a build that runs without a token.
- The entry point builds the site and has no subcommands.
- Rollback reduces risk but does not guarantee uninterrupted availability.

## Author

Sachin Kumar Singh · [GitHub](https://github.com/SKS-0212) · [LinkedIn](https://www.linkedin.com/in/sachin-kumar-singh-371710230/)
