# Contributing

This is a personal, unofficial Windows rewrite of Blanket. Issues and pull
requests are welcome, but the project intentionally stays small.

## Before submitting a change

1. Build the solution:

   ```powershell
   dotnet build Blanket.sln -p:Platform=x64
   ```

2. Run the tests:

   ```powershell
   dotnet test tests/Blanket.Core.Tests/Blanket.Core.Tests.csproj
   dotnet test tests/Blanket.Tests/Blanket.Tests.csproj
   ```

3. Keep UI changes consistent with WinUI, Windows 11 accessibility and the
   existing MVVM/service structure.
4. For new sounds, include the source URL, author and license, and update
   `SOUNDS_LICENSING.md`.

By contributing, you agree that your contribution is licensed under
GPL-3.0-or-later.
