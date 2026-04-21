# substore

`substore` is a Rust CLI for the Sub-Store API in `substore-openapi.yaml`.

## Install

```bash
make install-local
```

That installs the binary into `~/.local/bin/substore`.

## Config

Base URL precedence:

1. `--base-url`
2. `SUBSTORE_BASE_URL`
3. `~/.substore/config.toml`
4. built-in default from the bundled OpenAPI server

Initialize local config:

```bash
substore init --base-url https://your-sub-store.example.com/prefix
```

## Command surface

```bash
substore --help
substore --json doctor
substore resolve url <substore-url>
substore subs ...
substore collections ...
substore artifacts ...
substore files ...
substore modules ...
substore settings get|update
substore tokens list|create|delete
substore archives list|get|delete|restore
substore sync artifacts|artifact
substore sort subs|collections|artifacts|files|tokens|archives
substore preview sub|collection|file --body-file ./payload.json
substore parse proxy|rule --body-file ./payload.json
substore utils env|backup|refresh|node-info
substore storage export|restore
substore request <METHOD> <PATH>
```

## JSON policy

When `--json` is set, the CLI emits an envelope:

### Success

```json
{
  "ok": true,
  "data": {}
}
```

### Error

```json
{
  "ok": false,
  "error": {
    "kind": "api",
    "message": "...",
    "status": 404,
    "code": null,
    "details": null
  }
}
```

- JSON endpoints return the API payload under `data`.
- Text endpoints return `{ "content": "..." }` unless `--out` is used.
- File outputs return `{ "path": "...", "bytes": N }`.
- Dry runs return the request shape under `data` and do not send the request.
- `settings get` redacts obvious secret fields before printing.

## Examples

```bash
substore --json doctor
substore --json subs list
substore --json collections share my-col --target ClashMeta --query token=abc
substore --json tokens list --type sub --name my-sub
substore utils backup --action upload --dry-run
substore --json request GET /api/utils/env
```
