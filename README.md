# Hyprland Lock Notification POC

A minimal proof-of-concept for monitoring Hyprland screen lock/unlock events using the Wayland protocol.

## Usage

```bash
cargo run
```

The application will print:
- `locked` when the screen is locked
- `unlocked` when the screen is unlocked

## Requirements

- Hyprland compositor
- Rust toolchain

## Dependencies

- `wayland-client` - Wayland client library
- `wayland-protocols-hyprland` - Hyprland-specific Wayland protocols

## License

MIT