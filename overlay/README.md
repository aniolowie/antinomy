# Lab menu

A standalone Tacita settings panel in its own Windows window. It does not
attach to another program or depend on the existing C executable.

On 64-bit Windows, install stable Rust (MSVC toolchain), the Visual Studio C++
Build Tools, and a Windows SDK. From the lab repository root, run:

```powershell
cargo run --release --manifest-path overlay/Cargo.toml
```

The first build fetches Tacita and its dependencies. The menu uses Segoe UI from
the Windows Fonts directory. **Show status** displays a message, and **Blue
background** changes the window background. Both settings start off each run.
Close the native window to quit.

To add a toggle, add a `bool` field to `Menu` in `menu.rs` and pass a mutable
reference to it to `ui.checkbox`. Use the field to control your app's behavior.
`main.rs` is the Win32/D3D11 host, adapted from the upstream Tacita D3D11 example
under the included MIT license.
