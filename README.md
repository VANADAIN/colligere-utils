# Colligere Utils

Simple apps for testing ColligereNet as a framework.

## Prerequisite

Grant the utility app manifests from the `colligere` repository, then start the
local ColligereNet daemon API server:

```sh
make run-daemon ARGS="apps grant ../colligere-utils/manifests/datetime-status.json"
make run-daemon ARGS="apps grant ../colligere-utils/manifests/clipboard.json"
make run-daemon ARGS="apps grant ../colligere-utils/manifests/peers.json"
make daemon-api
```

## Datetime Status

```sh
cargo run --bin datetime-status
cargo run --bin datetime-status -- --peer <node-id>
cargo run --bin datetime-status -- --peer <node-id> --unix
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

Push text to a known peer's clipboard service:

```sh
cargo run --bin clipboard -- push --peer <node-id> "hello from device"
```

Pull a peer clipboard item and copy it into the local clipboard service:

```sh
cargo run --bin clipboard -- pull --peer <node-id>
```

## Peers

```sh
cargo run --bin peers
cargo run --bin peers -- show <node-id>
cargo run --bin peers -- remove <node-id>
```
