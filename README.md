# README Generator

  > Rust CLI that scaffolds structured GitHub README files for new projects —
  > born out of writing the same boilerplate too many times.

  ## Why

  Every new Rust/Flutter project I started needed the same README skeleton:
  title, badges, install, usage, contributing, license. Copy-pasting from old
  repos drifts and gets stale. This CLI generates a consistent, opinionated
  README from a few prompts.

  ## Features

  - Interactive prompts for project name, description, tech stack
  - Pre-built sections: Installation, Usage, Configuration, Contributing, License
  - Auto-inserts shields.io badges based on detected stack
  - Outputs a `README.md` ready to commit

  ## Install

  ```bash
  cargo install --git https://github.com/Nahianether/{{repo-name}}

  Or build from source:

  git clone https://github.com/Nahianether/{{repo-name}}
  cd {{repo-name}}
  cargo build --release

  Usage

  Run inside any project directory:

  readme-gen

  You'll be prompted for:
  - Project name & one-line description
  - Primary language / framework
  - License type (MIT, Apache-2.0, etc.)

  The generated README.md is written to the current directory.

  Tech stack

  - Rust — single static binary, zero runtime deps
  - clap — CLI argument parsing
  - dialoguer — interactive prompts
  - handlebars — template rendering

  Roadmap

  - Template customization via config file
  - Pre-built templates for Flutter, Tauri, Axum projects
  - Auto-detect stack from existing project files

  License

  MIT — see LICENSE (./LICENSE).
