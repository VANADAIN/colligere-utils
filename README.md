# Colligere Utils

Simple apps for testing ColligereNet as a framework.

## Prerequisite

Start the local ColligereNet daemon API server from the `colligere` repository:

```sh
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
