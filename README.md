# Colligere Utils

Simple apps for testing ColligereNet as a framework.

## Prerequisite

Grant the utility app manifests from the `colligere` repository, then start the
local ColligereNet daemon API server:

```sh
make run-daemon ARGS="apps grant ../colligere-utils/manifests/datetime-status.json"
make run-daemon ARGS="apps grant ../colligere-utils/manifests/clipboard.json"
make daemon-api
```

## Datetime Status

```sh
cargo run --bin datetime-status
```

## Decentralized Clipboard

Publish local clipboard text into the daemon's first clipboard service:

```sh
cargo run --bin clipboard -- publish "hello from device"
```

Read the current daemon clipboard item:

```sh
cargo run --bin clipboard -- get
```
