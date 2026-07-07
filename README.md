# Colligere Utils

Simple apps for testing ColligereNet as a framework.

Remote peer commands use generic ColligereNet service requests. They require the
target node to expose a matching app-layer service handler; the framework no
longer contains built-in clipboard or datetime handlers.

## Prerequisite

Grant the utility app manifests from the `colligere` repository when you need
remote peer calls, then start the local ColligereNet daemon API server:

```sh
make run-daemon ARGS="apps grant ../colligere-utils/manifests/datetime-status.json"
make run-daemon ARGS="apps grant ../colligere-utils/manifests/clipboard.json"
make run-daemon ARGS="apps grant ../colligere-utils/manifests/peers.json"
make daemon-api
```

## Datetime Status

Without `--peer`, the utility reads local system time directly. With `--peer`,
it sends a generic `remote.services.request` call for `colligere.datetime.v1`.

```sh
cargo run --bin datetime-status
cargo run --bin datetime-status -- --peer <node-id>
cargo run --bin datetime-status -- --peer <node-id> --unix
```

## Decentralized Clipboard

Publish local clipboard text through the utility app:

```sh
cargo run --bin clipboard -- publish "hello from device"
```

Read the current system clipboard through the utility app:

```sh
cargo run --bin clipboard -- get
```

Push text to a known peer's clipboard service through the generic SDK service
request API:

```sh
cargo run --bin clipboard -- push --peer <node-id> "hello from device"
```

Pull a peer clipboard item and copy it into the local system clipboard:

```sh
cargo run --bin clipboard -- pull --peer <node-id>
```

## Peers

```sh
cargo run --bin peers
cargo run --bin peers -- show <node-id>
cargo run --bin peers -- remove <node-id>
```
