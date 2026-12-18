# Contributing

This is a personal, unofficial Windows rewrite of Blanket. Issues and pull
requests are welcome, but the project intentionally stays small.

## Before submitting a change

1. Build and run the app:

   ```powershell
   cargo build -p blanket
   cargo run -p blanket
   ```

2. Run the tests:

   ```powershell
   cargo test
   ```

3. Keep UI code in `crates/blanket-app` and non-UI behavior in
   `crates/blanket-core`. New logic in the core should have a unit test.
4. Keep UI changes consistent with WinUI 3, Windows 11 accessibility and the
   existing component/controller structure.
5. For new sounds, include the source URL, author and license, and update
   `SOUNDS_LICENSING.md`. Add the embedded file to
   `crates/blanket-app/src/assets.rs` and `blanket-core`'s built-in sound list.

By contributing, you agree that your contribution is licensed under
GPL-3.0-or-later.
