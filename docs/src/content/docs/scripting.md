---
title: Scripting with JSON
description: Use --output json for machine-readable output you can pipe into jq and automation.
---

Every command accepts a global `--output` flag. The default is `table` (human-readable); `json` emits raw, pretty-printed JSON suitable for scripting.

```bash
bitbucket repo list myworkspace --output json
```

## How JSON mode behaves

- **List commands** print the array of items (an empty result is `[]`), with no "more available" notices.
- **View commands** print the single entity.
- **Mutations** print the returned entity, or `{"ok": true}` when the API returns no body.
- **Errors** go to stderr as text, so stdout always contains valid JSON (or nothing).
- **Confirmation prompts** still run for destructive commands; pass `--yes` for non-interactive use.
- **Raw-output commands** — `pr diff`, `pr patch`, `commit diff`, `file cat` — emit their raw text unchanged so they stay pipe-friendly.

## Paging through a listing

A bare array does not say whether more pages exist. Add the global `--page-info` flag and these listings print an object instead: `pr list`, `pr list-comments`, `pr activity`, `pr commits`, `pr diffstat`, `pr pipelines`, `pr task list`, `pipeline list` and `repo list`.

```json
{ "values": [ ... ], "has_more": true, "next_cursor": "ctx=...&pagelen=25", "page": 1, "size": 140 }
```

Pass `next_cursor` back unchanged with `--cursor` to fetch the next page; stop when `has_more` is `false`. The cursor keeps the filters and page size of the first call. `pr task list` always returns every task, so its `has_more` is `false`. `pr list-comments` with a cursor, or with `--page-info`, returns one page of the newest comments (at most 100), oldest first, and its cursor reaches the older ones.

```bash
cursor=""
while :; do
  page=$(bitbucket pr activity myworkspace/myrepo 42 --output json --page-info ${cursor:+--cursor "$cursor"})
  echo "$page" | jq -c '.values[]'
  [ "$(echo "$page" | jq -r .has_more)" = true ] || break
  cursor=$(echo "$page" | jq -r .next_cursor)
done
```

The MCP server always asks for this form, so an agent sees `has_more` and passes `next_cursor` as the `cursor` argument.

## Examples

Get the clone URL of every repository in a workspace:

```bash
bitbucket repo list myworkspace --output json \
  | jq -r '.[].links.clone[] | select(.name=="ssh") | .href'
```

List open pull request titles:

```bash
bitbucket pr list myworkspace/myrepo --state open --output json \
  | jq -r '.[].title'
```

Fail a CI step when a PR has unresolved tasks:

```bash
count=$(bitbucket pr task list myworkspace/myrepo 42 --output json \
  | jq '[.[] | select(.state=="UNRESOLVED")] | length')
[ "$count" -eq 0 ] || { echo "$count unresolved task(s)"; exit 1; }
```
