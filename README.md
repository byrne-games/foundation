# foundation

Shared foundations for projects:

- `crate/`: shared Bevy plugins (dev tools, logging, crash logs, build info, settings paths, feature flags)
- `.github/workflows/`: reusable CI and release workflows
- `template/`: cargo-generate template for new games

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

## Development

Everything runs inside the `gamedev` distrobox:

```sh
distrobox assemble create --file distrobox.ini
distrobox enter gamedev
```

Install [mise](https://mise.jdx.dev/getting-started.html) and activate it in your shell. Then, in this folder:

```sh
mise trust
mise run setup
```

Run `mise run check` before pushing. It runs the same checks as CI.

Run git and editors (Zed) from inside the box so hooks and rust-analyzer see the toolchain.
