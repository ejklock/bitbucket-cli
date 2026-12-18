# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.6.1] - 2026-12-17

### Fixed

- `bitbucket repo download get` panicked on every call, with or without `-o`:
  its output path flag shared the long name `--output` with the global
  table/json format flag. The path flag is now `-o, --output-file <PATH>`;
  `-o` is unchanged.

## [1.6.0] - 2026-12-03

### Added

- MCP operations for pull request tasks: `pr_task_list` on `bitbucket_read`
  (every task, across all pages), `pr_task_add` and `pr_task_resolve` on
  `bitbucket_write`.
- Listings take `--cursor`: `pr list`, `pr list-comments`, `pr activity`,
  `pr commits`, `pr diffstat`, `pr pipelines`, `pipeline list` and `repo list`
  fetch the page a previous `next_cursor` names. `pr activity`, `pr commits`,
  `pr diffstat`, `pr list-comments` and `pr pipelines` could only return their
  first page before. The MCP operations take the same `cursor` argument.
- Global `--page-info` flag: with `--output json`, a listing prints
  `{values, has_more, next_cursor, page, size}` instead of a bare array. The
  MCP server always sets it, so an agent can tell a partial list from a
  complete one.

### Changed

- In table mode, a listing with more results prints the `--cursor` that
  fetches them instead of a `--limit` or `--page` hint.

### Fixed

- `bitbucket pipeline view` (and the MCP `pipeline_view`) showed at most 10
  steps, the API's default page: a pipeline with more steps looked shorter
  than it was. It now reads every page of steps.

## [1.5.1] - 2026-11-29

### Fixed

- The `bitbucket-agent` npm package loads in OpenCode 2, which refused it at
  start ("Plugin must export a default definition with an id and an effect
  or setup function"). It now gives OpenCode 2 the `bitbucket` MCP server and
  the `bitbucket` skill, keeps a user's own `bitbucket` server or skill, and
  still loads in OpenCode 1.x.

## [1.5.0] - 2026-11-26

### Added

- `bitbucket pipeline view --wait` (`-w`) waits for a pipeline that is
  already running until it is completed, halted or paused, then prints the
  same view as without the flag. A pipeline already settled returns at once.
- The MCP operation `pipeline_view` takes `wait`, so an agent can follow a
  deploy in progress. The call runs as an MCP task when the client declares
  the tasks extension.

### Fixed

- Commands no longer fail with "Failed to restrict profile database file"
  when the profile database already has mode 0600 but sits on a read-only
  filesystem, such as an agent sandbox. The database is chmodded only when
  its mode is not 0600.

## [1.4.2] - 2026-11-25

### Added

- The release workflow publishes the `bitbucket-agent` npm package on every
  release tag through npm trusted publishing, with provenance. A prerelease
  version goes to the `next` dist-tag.

## [1.4.1] - 2026-11-25

### Fixed

- The macOS release assets `bitbucket-darwin-arm64.tar.gz` and
  `bitbucket-darwin-amd64.tar.gz` are published again, built on an Intel
  macOS runner. The 1.4.0 release has no macOS assets because its macOS job
  never got a runner.

## [1.4.0] - 2026-11-25

### Added

- `bitbucket mcp` serves the bitbucket skill as the resource
  `skill://bitbucket/SKILL.md` over the MCP skills extension, and its server
  instructions point at it.
- `bitbucket mcp` runs long tool calls as MCP tasks for clients that declare
  the tasks extension: a pipeline trigger or rerun that waits, PR pipelines,
  pipeline logs and listings above 25 items. A progress heartbeat runs every
  5 s; cancelling the task or closing the client stops the call.
- `bitbucket pipeline rerun --wait` (`-w`) waits for the rerun pipeline like
  `pipeline trigger --wait`.

### Changed

- `bitbucket mcp` publishes compact per-tool schemas: `tools/list` drops from
  about 9 KB to 2.5 KB. The per-operation arguments now live in the skill.

## [1.3.3] - 2026-11-23

### Fixed

- The macOS release assets `bitbucket-darwin-arm64.tar.gz` and
  `bitbucket-darwin-amd64.tar.gz` are published again. The 1.3.2 release job
  stopped at its architecture check, so 1.3.2 has no macOS assets.

## [1.3.2] - 2026-11-17

### Changed

- The macOS release assets `bitbucket-darwin-arm64.tar.gz` and
  `bitbucket-darwin-amd64.tar.gz` now hold the same universal binary
  (Apple silicon and Intel), built by one macOS job instead of two.

## [1.3.1] - 2026-11-16

### Fixed

- The CLI exits as soon as its command returns instead of waiting for a
  pending standard-input read, which could hold `bitbucket mcp` open after an
  error until the next input line or end of input.

## [1.3.0] - 2026-11-14

### Added

- `bitbucket mcp` serves the CLI as MCP tools over stdio for AI agents:
  `bitbucket_read` (read-only: `pr_list`, `pr_view`, `pr_diff`,
  `pr_diffstat`, `pr_commits`, `pr_statuses`, `pr_activity`,
  `pr_list_comments`, `pr_view_comment`, `pr_pipelines`, `pipeline_list`,
  `pipeline_view`, `repo_list`, `repo_view`) and `bitbucket_write`
  (destructive: `pr_create`, `pr_edit`, `pr_comment`, `pr_approve`,
  `pr_unapprove`, `pr_request_changes`, `pr_merge`, `pr_decline`,
  `pipeline_trigger`, `pipeline_stop`, `pipeline_rerun`). Both accept an
  optional `profile` and `workspace`. Each call runs the binary itself with
  `--output json`.
- Plugins: install from this repository's marketplace in Claude Code
  (`claude plugin marketplace add ejklock/bitbucket-cli`, then
  `claude plugin install bitbucket@bitbucket`) and Codex; the npm package
  `bitbucket-agent` adds the MCP server and the skill to OpenCode and the
  skill to Pi.
- `install.sh` (Linux and macOS, amd64 and arm64) and `install.ps1`
  (Windows x64) install the binary from this fork's GitHub releases.

### Fixed

- The release PKGBUILD and APKBUILD build this fork at the current version;
  they built the upstream project's 1.0.1 before. The MSI carries the
  current version instead of 1.0.1.
- Debug builds no longer overflow the 1 MiB main-thread stack on Windows:
  the CLI runs on a thread with an 8 MiB stack.

### Changed

- README and crate metadata present this fork (repository, homepage,
  documentation, keywords), crediting the upstream
  [quinnjr/bitbucket-cli](https://github.com/quinnjr/bitbucket-cli).
  `cargo install bitbucket-cli` installs the upstream crate; install this
  fork from its releases or with
  `cargo install --git https://github.com/ejklock/bitbucket-cli`.

## [1.2.1] - 2026-10-07

### Fixed

- Release workflow declares `permissions: contents: write`, so it can create
  the GitHub release and upload assets where the default workflow token is
  read-only (such as forks).

## [1.2.0] - 2026-10-07

### Added

- Named auth profiles: several Bitbucket accounts coexist, chosen per command by
  the global `--profile <name>` flag, then `BITBUCKET_PROFILE`, then the only
  stored profile. `auth list` shows name, method, username and workspace
  (`--output json` supported); `auth status` shows the active profile;
  `auth login --workspace W` stores W as the profile's default workspace, and
  that default sits between `--workspace` and the config default.
  Profile metadata lives in `bitbucket.db` in the config directory
  (`BITBUCKET_DB` overrides the path); secrets stay in the system keychain. On Linux/BSD with no reachable Secret
  Service, `auth login` stores the secret in the database row (mode 0600) with a
  one-line warning instead of failing; macOS, Windows and every other keyring
  error still fail loudly.

### Changed

- `auth logout` removes only the selected profile. A credential saved by an
  earlier version is migrated to the profile `default` on first use, and the
  plain-text `credentials.json` fallback is replaced by the database.

## [1.1.0] - 2026-08-31

### Added

- repo webhook: `create` and `update` accept `--secret <SECRET>` to configure
  the signing secret Bitbucket uses to generate the `X-Hub-Signature` HMAC
  header; `update --clear-secret` removes a configured secret. Pass `--secret -`
  to read the secret from stdin so it never appears in the process list or
  shell history. `view` shows whether a secret is set, and `list` gains a
  `SECRET` column. On `update`, the secret is left untouched unless `--secret`
  or `--clear-secret` is passed, so the GET-then-PUT merge never clobbers an
  existing secret; the read model never re-exposes a plaintext secret returned
  by the API.

## [1.0.1] - 2026-07-27

### Changed

- Repository transferred to `github.com/quinnjr/bitbucket-cli`. The crate's
  `repository`, `homepage`, and `documentation` metadata, along with all badges,
  install commands, and packaging sources, now point at the new location; the
  documentation site moved to <https://quinnjr.github.io/bitbucket-cli/>.
- Rebranded from Pegasus Heavy Industries to `quinnjr`; copyright is now held by
  Joseph Quinn, and support/funding links point to <https://quinnjr.dev>.
- Rebuilt the documentation site with Astro + Starlight and adopted the Git Flow
  branching model.

## [1.0.0] - 2026-07-21

### Added

- Global `--output <table|json>` flag on every command; `--output json` emits
  raw pretty-printed JSON for scripting.
- New top-level `user` command: `whoami`, `view`, `emails`.
- repo: new subcommand groups `branch`, `tag`, `commit`, `file`, `webhook`,
  `branch-restriction`, `reviewer`, `permission`, `deploy-key`, `environment`,
  `deployment`, and `branching-model`; new `watchers` and `forks` commands;
  `download get`; `list` filters (`--role`, `-q/--query`, `--sort`, `--page`);
  `create` flags `--language`, `--issues`, `--wiki`, `--website`, and
  `--main-branch`; `update --website`.
- pr: new `edit`, `unapprove`, `request-changes`, `unrequest-changes`,
  `commits`, `statuses`, `diffstat`, `activity`, and `patch` commands; a `task`
  group (`list`, `add`, `resolve`, `reopen`, `delete`); comment management
  (`edit-comment`, `delete-comment`, `resolve-comment`, `unresolve-comment`);
  `create --reviewers`; `list` accepts a repeatable `--state` plus
  `-q/--query`, `--sort`, and `--page`; `comment --path/--line/--parent` for
  inline and threaded comments.
- issue: new `edit`, `delete`, `comments`, `vote`/`unvote`, `watch`/`unwatch`,
  `changes`, `components`, `milestones`, `versions`, an `attachment` group
  (`list`, `add`, `delete`), `edit-comment`, and `delete-comment` commands;
  `list` filters (`--kind`, `--priority`, `--assignee`, `--reporter`,
  `-q/--query`, `--sort`, `--page`);
  `create --assignee/--component/--milestone/--version`; `view --comments`.
- pipeline: `trigger --var/--secured-var/--commit`; `list --status/
  --target-branch/--sort/--page`; `view --step/--full-logs`; `stop --uuid`;
  new `variable`, `workspace-variable`, `schedule`, `cache`, `config`, and
  `rerun` commands.
- workspace: new `view`, `members`, and `permissions` commands and a `project`
  group (`list`, `view`, `create`, `edit`, `delete`); `list` gained `--role`,
  `-q/--query`, `--sort`, `--limit`, and `--all`.

### Changed

- `workspace list` now fetches a single page by default and supports filter
  flags; pass `--all` to fetch every page as before.
- `issue list` now composes the individual filter flags into a single BBQL
  `q=` expression; `--query` overrides the individual flags.
- Library API: `BitbucketClient::update_pull_request` now takes an
  `UpdatePullRequestRequest` body; `BitbucketClient::list_issue_comments` now
  takes a `pagelen: Option<u32>` argument; `models::UserRef` has been reshaped
  to optional `uuid`/`username` fields. Public request/filter structs are now
  `#[non_exhaustive]`, and the internal `*_filtered` client methods and their
  filter structs are `pub(crate)`, so the stable library surface is smaller.
- Config: the unused `[defaults] repository` and `[display]` (`color`, `pager`)
  keys have been removed; they were never read.

### Fixed

- `pr checkout` no longer fetches from the wrong repository: it verifies that
  `origin` points at the PR's repository, refuses PRs that come from forks
  (with instructions to fetch manually), and fast-forwards a stale local
  branch to the fetched tip instead of silently reusing it.
- `pipeline trigger --wait` no longer hangs forever on pipelines that enter
  the Paused state; it now reports that a manual resume is required.
- The `User-Agent` header now carries the real crate version.
- `UserLinks.self` now deserializes correctly from the API's `self` key.

### Removed

- Dead `get_main_branch` and `list_branches` functions from the repos API
  module (superseded by the refs API).
- Dead `defaults.repository` config field.
- Dead TUI `load_all_data` method.

## [0.4.0] - 2026-07-21

### Breaking

- The `-w` short flag has been removed from the global `--workspace` option; use
  `--workspace` instead. Local `-w` shorts on subcommands (e.g. `repo view --web`,
  `repo fork --workspace`) are unchanged.
- The global `-r`/`--repo` flag has been removed. It was never functional; pass a
  `workspace/repo-slug` argument or use the new bare-slug fallback instead.
- Repository arguments with empty path components (e.g. `workspace/` or `/repo`)
  are now rejected instead of being passed through.
- Library API: the `Cli::repo` field has been removed; the
  `tui::views::{dashboard,repos,prs,issues}` modules have been removed;
  `models::Workspace` gained the `is_private` and `created_on` fields;
  `BitbucketClient::list_pr_comments` has been replaced by
  `list_recent_pr_comments` (bounded, newest-first).
- The Arch release asset has been renamed from
  `bitbucket-cli-<version>-x86_64.pkg.tar.zst` to
  `bitbucket-cli-<version>-x86_64-linux.tar.zst`. It is a plain binary tarball,
  not a pacman package; use `packaging/arch/PKGBUILD` to build a real package.
- `issue list --state` filtering is now sent as Bitbucket's `q=` BBQL query
  parameter instead of a bare `state=` parameter.

### Added

- `workspace list` command.
- `repo update` command.
- `repo move` command.
- Bare repo-slug arguments (e.g. `repo view my-repo`) now resolve against
  `--workspace` or the configured default workspace.
- `repo list` accepts an omitted workspace, and `repo create` accepts
  `workspace/name` or a bare name, resolving the workspace the same way.
- `repo download` — upload, list, and delete repository download artifacts
  (contributed in #69).

### Fixed

- Debug-build panic on `repo view`, `pr view`, and `issue view` caused by the
  `-w` short-flag collision.
- The default workspace is now read from `[auth] default_workspace` (the key
  documented in the README), with `[defaults] workspace` kept as a legacy
  fallback.
- The OAuth callback now requires the CSRF `state` parameter and fails cleanly
  when authorization is denied instead of hanging.
- `pipeline view --build` and `pipeline stop --build` now find builds beyond the
  100 most recent.
- The TUI loads repositories once and surfaces load failures instead of silently
  showing an empty list.
- Packaging versions realigned across Cargo.toml, the Windows MSI config, and
  the Arch/Alpine package files.
- Docs corrected: supported auth methods, config file path, versions, and links.
