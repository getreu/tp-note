# Tp-Note: File-Centric Markdown Note-Taking

**Rust note-taking tool that captures clipboard content or AI output into
template-driven Markdown files with synchronized filenames and no database.**

[![Cargo](https://img.shields.io/crates/v/tpnote.svg)](https://crates.io/crates/tp-note)
[![Documentation](https://docs.rs/tpnote-lib/badge.svg)](https://docs.rs/tpnote-lib)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)](https://gitlab.com/getreu/tp-note)

# Overview of Tp-Note

Tp-Note is a versatile note-taking tool designed for both desktop and console
environments. It allows users to create, edit, and manage notes efficiently.
Tp-Note is designed to bridge the gap between unstructured clipboard data and
organized, local file storage. It is built in Rust and follows a "file-centric"
approach where the filename itself acts as a synchronized piece of metadata.
This tool suits users looking for a simple yet powerful way to manage their
notes across different platforms.

![Screenshot](./assets/tpnote-screenshot.png)

A more sophisticated example using the “Zettelkasten” scheme:

![Screenshot-Zettelkasten](./assets/tpnote-screenshot-zettelkasten.png)

## Key Features

- **Clipboard Integration**: Tp-Note can save and edit clipboard content as note
  files, making it easy to capture information quickly.
- **Template System**: Customizable templates control how note content and
  filenames are composed.
- **Markdown Support**: Users can convert HTML content to Markdown. Notes
  are rendered from Markdown to HTML when viewed with Tp-Note's internal web
  server.[^rst]
- **Plain Markdown Viewer/Editor**: Tp-Note can open, view, and edit any plain
  Markdown file without adding Tp-Note's YAML header. Notes are navigated in
  your web browser and edited in your text editor.
- **File Management**: Notes are created from existing files or directories.
  Every note is one Markdown file and links to others by their filename or by
  their sort tag.
- **Metadata Automation**: Filename and YAML header are two representations of
  the same metadata, which Tp-Note keeps in sync. The metadata itself is
  generated automatically.

[^rst]:
    Notes with the `.rst` extension are rendered as ReStructuredText. Only a
    small subset of its syntax is supported, and this feature is experimental.
    HTML clipboard content is not converted to ReStructuredText; its plain
    text version is inserted instead.

## Usage Examples

| Action                       | Command Example                                  |
| ---------------------------- | ------------------------------------------------ |
| Create a note from clipboard    | `tpnote` (when clipboard contains text)          |
| Convert HTML to Markdown        | `curl https://example.com` \| `tpnote`           |
| View a plain Markdown file      | `tpnote --view myfile.md`                        |
| Edit a plain Markdown file      | `tpnote myfile.md`                               |
| Convert plain Markdown to Tp-Note | `tpnote --add-header myfile.md`                |
| Edit an existing Tp-Note file   | `tpnote ./path/to/note.md`                       |
| Generate PDF from a note        | `tpnote -x - note.md` \| `weasyprint - note.pdf` |

## User review

_On Tue, 2023-12-19 at 12:58 +1100, Dev Rain wrote:_

> _Found Tp-Note awhile back and it has become part of my daily workflow,
> and indeed part of my daily note-taking life. I wanted to extend my
> thanks; so thank you.
> dev.rain_

Read more in [Tp-Note’s user manual], [Download Tp-Note] or visit the project
page: [Tp-Note - Minimalistic note-taking].

---

# Documentation

User documentation:

- Introductory video

  [Tp-Note - Most common use cases - YouTube]

- Project page:

  [Tp-Note's project page], which
  you are reading right now, lists where you can download _Tp-Note_ and gives
  an overview of _Tp-Note_'s resources and documentation.

- User manual:

  The user manual showcases how to best use use _Tp-Note_ and how to integrate it
  with your file manager.

  [Tp-Note user manual - html]

  [Tp-Note user manual - pdf]

- Unix man-page:

  The Unix man-page is _Tp-Note_'s technical reference. Here you learn how to customize
  _Tp-Note_'s templates and how to change its default settings.

  [Tp-Note manual page - html]

  [Tp-Note manual page - pdf]

- [Blogposts about Tp-Note]

Developer documentation:

- API documentation

  _Tp-Note_'s program code documentation targets mainly software developers.
  The code is split into a library [tpnote-lib] and the command line application
  [tpnote]. The advanced user may consult the [Tp-Note's config module
  documentation] and the [constants in the API documentation] which explain
  the various settings. Most of them can be customized through _Tp-Note_'s
  configuration file.

# Source code

Repository:

- [Tp-Note on Gitlab]

- [Tp-Note on Github (mirror)]

## Distribution

### Download from the GitHub releases page

All precompiled binaries, installer packages and the documentation are published
on the GitHub releases page — the single official download location:

* [Tp-Note releases on GitHub][Releases - getreu/tp-note]

Open the [latest release] and download the asset for your platform from its
_Assets_ list. Every release provides the following files (`<version>` is the
release number, e.g. `1.27.6`):

| Asset | Platform / use |
| ----- | -------------- |
| `tpnote-<version>-x64.msi` | **Windows installer** (recommended on Windows) |
| `tpnote_<version>_amd64.deb` | **Debian / Ubuntu installer** (x86-64) |
| `tpnote-<version>-x86_64-unknown-linux-gnu.tar.gz` | Linux x86-64 (glibc), standalone binary |
| `tpnote-<version>-x86_64-unknown-linux-musl.tar.gz` | Linux x86-64, static (musl) — headless/console/servers |
| `tpnote-<version>-aarch64-unknown-linux-gnu.tar.gz` | Linux ARM64 / Raspberry Pi 64-bit |
| `tpnote-<version>-armv7-unknown-linux-gnueabihf.tar.gz` | Linux ARMv7 / Raspberry Pi 32-bit |
| `tpnote-<version>-x86_64-pc-windows-gnu.zip` | Windows x86-64, standalone binary |
| `tpnote-<version>-x86_64-apple-darwin.tar.gz` | macOS (Intel) |
| `tpnote-<version>-aarch64-apple-darwin.tar.gz` | macOS (Apple Silicon) |
| `tpnote-<version>-docs.tar.gz` | User manual and man page (HTML, PDF, man) |
| `tpnote-<version>-winget-manifests.tar.gz` | winget manifests (Windows Package Manager) |

Each `.tar.gz` / `.zip` archive contains a single, stripped `tpnote` executable;
the `.deb` and `.msi` are installer packages.

### Tp-Note Microsoft Windows installer package

Download and run `tpnote-<version>-x64.msi` from the [latest release].

As this early version of the Windows installer is not signed yet, Windows
will show the error message “Windows protected your PC”. As a work-around,
when you click on the link “More info”, a ”Run anyway” button will appear
allowing you to continue the installation process. In general, regardless
of where a program comes from, I recommend checking every installable
file with [VirusTotal].

Once installation is complete, right-click on the Desktop and select "Show
more options" to find the "New Tp-Note" entry in the menu.

### Tp-Note Debian/Ubuntu installer package

Download `tpnote_<version>_amd64.deb` from the [latest release] and install it:

```sh
sudo dpkg -i tpnote_<version>_amd64.deb
```

### Standalone binaries for Windows, macOS and Linux

Prefer a bare executable? From the [latest release], download the `.tar.gz`
(Linux/macOS) or `.zip` (Windows) archive for your target (see the table above),
unpack the single `tpnote` binary and place it on your `PATH` (see the
[Installation](#installation) section below).

## Tp-Note in official package repositories

### Windows Package Manager (winget) Distribution

Tp-Note is also available through the Windows Package Manager. To install:

```powershell
winget install -e --id getreu.tpnote
```

Following installation, right-click the Desktop and click "Show more options" to
reveal the "New Tp-Note" context menu entry.

### Tp-Note on NixOS

- An official package is available on NixOS:

  ```nix
  environment.systemPackages = [ pkgs.tpnote ];
  ```

### Get Tp-Note with the Nix package manager

- First install the [Nix package manager](https://nixos.org/download)
  available for Linux, MacOS and Windows (WSL2).
  Alternatively, for Linux there are also [prebuilt Deb/Pacman/Rpm
  Nix installers](https://nix-community.github.io/nix-installers/)
  available.

  Once you have the Nix package manager installed on your system,
  try out Tp-Note with:

  ```nix
  nix-shell -p tpnote
  ```

  or follow installation instructions here:
  [NixOS packages - tpnote](https://search.nixos.org/packages?channel=unstable&show=tpnote&from=0&size=50&sort=relevance&type=packages&query=tpnote)

## Other resources

- The Unix man page ships inside `tpnote-<version>-docs.tar.gz` (see the
  [latest release]); unpack it and copy to `/usr/local/share/man/man1`.

- Copy Tp-Note's icon to `/usr/local/share/icons/`:
  - [tpnote.svg]

# Installation

Tp-Note can be installed via a Windows installer package or by placing the
binary directly on your desktop for easy access. It is recommended to integrate
it into your file manager's context menu for convenience.

Depending on the availability of installer packages for your operating
system, the installation process is more or less automated. For Windows
users the fully automated installer `tpnote-<version>-x64.msi` is available on
the [latest release]. After installation, click right on the desktop and select
"Show more options", then "New Tp-Note" to get started. For more information,
please consult the [Distribution section](#distribution) above and the
[Installation section] in _Tp-Note_'s manual.

## Upgrading

This section only applies to you if you have overwritten some of Tp-Note's
internal default configuration values with a custom configuration file. Learn
more about how the configuration is merged from different file locations in the
[Customization section] of Tp-Note's manual page.

While upgrading _Tp-Note_, new features may cause a change in _Tp-Note_'s
configuration file structure. If one of your configuration files becomes
incompatible, Tp-Note does not abort: it skips that one file, logs an error,
and continues with the rest of the merged configuration (falling back to the
built-in default for whatever the skipped file used to override), e.g.:

```
*** ERROR:
Ignoring configuration file:
---
"/home/joe/.config/tpnote/tpnote.toml"

invalid length 3, expected fewer elements in array in `viewer.served_mime_types`
```

The note file is still processed normally, but Tp-Note exits with status `5`
instead of `0`, so that scripts calling Tp-Note can detect the condition. If
Tp-Note sources more than one configuration file, consider the possibility
of syntax errors in any of these files (cf. [Customization section] of
Tp-Note's man-page). Fix the reported file, or delete it to fall back to the
built-in defaults.

# Building

If the above precompiled binaries do not suite you, you can
compile _Tp-Note_ yourself.

1.  [Install Rust]

2.  Download, compile and install _Tp-Note_:

    **Building on Linux**

    ```sh
    cargo install tpnote
    sudo cp ~/.cargo/bin/tpnote /usr/local/bin
    # Download icon
    cd /usr/local/share/icons
    sudo wget https://blog.getreu.net/projects/tp-note/assets/tpnote.svg
    ```

    On Linux, Tp-Note displays errors and debug messages as notifications.
    This requires a Linux/BSD based desktop environment that follows the XDG
    specification, e.g. KDE, Gnome, XFCE, LXDC, Mate (and most
    others).[^no-message-box]

    [^no-message-box]:
        In case an XDG desktop environment is not available, you
        can opt out notifications and message boxes by omitting the `message-box`
        feature by adding
        `--no-default-features --features lang-detection,read-clipboard,renderer,viewer,mermaid,latex`
        to `cargo install tpnote`.
        Now, all error messages are dumped on the console from
        where you started _Tp-Note_ into `stderr`.

    **Recommended Linux console and server version**

    The full-featured version of _Tp-Note_ depends on GUI libraries like Xlib
    which might not be available on a headless system. Either download the Musl
    archive `tpnote-<version>-x86_64-unknown-linux-musl.tar.gz` from the
    [latest release] or compile _Tp-Note_ yourself without default features:

    ```sh
    cargo install --no-default-features \
      --features lang-detection,renderer,mermaid,latex tpnote
    sudo cp ~/.cargo/bin/tpnote /usr/local/bin
    ```

    If Tp-Note's binary size if of concern, omit the `lang-detection` feature
    in the `cargo` invocation above. The `lang-detection` feature causes 95%
    of the final binary size because of its extensive language models.

    **Building on Windows and macOS**

    Build the full-featured version[^win] with:

        cargo install tpnote

    [^win]:
        When building for Windows or macOS, it does not make sense to exclude
        the `message-box` feature, because - under Windows and macOS - it does not
        rely on the notification library. Instead, it uses direct OS-API calls for
        popping up alert boxes. As these calls have no footprint in binary size or
        speed, always keep the `message-box` feature compiled in.

## Cross compilation

Tp-Note supports cross-compilation for multiple architectures. There are two
independent ways to do this: with the standard Rust toolchain (`rustup` +
`cargo`), or with Nix, if you already work in a Nix/NixOS environment. Pick
one — they are not meant to be mixed.

### Standard cross compilation (rustup + cargo)

The project includes pre-configured cross-compilation settings in
`.cargo/config.toml`. This is the recommended path if you are not using Nix.

**Building for Debian/Ubuntu, including Raspberry Pi (Recommended)**

Install the cross-compiler toolchains:

```sh
sudo apt update
sudo apt install crossbuild-essential-armhf crossbuild-essential-arm64
```

Build for Raspberry Pi 32-bit (ARMv7):

```sh
rustup target add armv7-unknown-linux-gnueabihf
cargo build --release --target armv7-unknown-linux-gnueabihf
```

The binary will be at:
`target/armv7-unknown-linux-gnueabihf/release/tpnote`

Build for Raspberry Pi 64-bit (ARM64):

```sh
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
```

The binary will be at:
`target/aarch64-unknown-linux-gnu/release/tpnote`

**Building for Musl Linux (static)**

For a fully static binary that works on any Linux distribution:

```sh
rustup target add x86_64-unknown-linux-musl
sudo apt install musl-tools
cargo build --release --target x86_64-unknown-linux-musl
```

**Building for Windows**

```sh
rustup target add x86_64-pc-windows-gnu
sudo apt install binutils-mingw-w64 mingw-w64
cargo build --release --target x86_64-pc-windows-gnu
```

### Cross compilation with Nix

The recommended way on NixOS, instead of `rustup`/`cargo` above, is to use
the Nix flake. The flake offers separate targets for standard Linux and for
NixOS itself — see the comments at the top of `flake.nix` for the full
compatibility matrix and rationale.

**Building for standard Linux (glibc, portable binary)** — architectures: `x86_64`,
`armv7` (Raspberry Pi 32-bit), `aarch64` (Raspberry Pi 64-bit / ARM servers).
Compatible with Debian 11+, Ubuntu 20.04+, Raspberry Pi OS:

```sh
# Build for x86_64
nix build .#tpnote-x86_64-unknown-linux-gnu

# Build for ARMv7 (32-bit) for Raspberry Pi
nix build .#tpnote-armv7-unknown-linux-gnueabihf

# Build for ARM64 (64-bit) for Raspberry Pi and ARM servers
nix build .#tpnote-aarch64-unknown-linux-gnu

# Build the Debian package (for x86_64 only)
nix build .#tpnote-deb
```

**Building for NixOS (native Nix-store binary)** — architecture: `x86_64`. Runs via
`nix run`/`nix build` on NixOS (or any host with access to the same Nix
store), but will not run if copied to a system without that store:

```sh
nix build
```

**Building a static and portable (musl) binary** — architecture: `x86_64`.
Fully static, no dynamic interpreter at all: runs unmodified on both NixOS and
any standard Linux distribution:

```sh
nix build .#tpnote-x86_64-unknown-linux-musl
```

**Building for Windows** — architecture: `x86_64`:

```sh
nix build .#tpnote-x86_64-pc-windows-gnu
```

To also package the binary as a Windows installer (`.msi`), use
`scripts/18-make-win-msi-package.nu`, which builds the binary above and then
packages it via the `wix/` flake's dev shell (WiX Toolset running under Wine).
Unlike the `nix build` commands above, this does not produce `./result`; it
writes the finished installer to `build/tpnote-<version>-x64.msi`:

```sh
nu scripts/18-make-win-msi-package.nu
```

The `nix build` commands above put their binaries in the Nix store, symlinked
as `./result`. Copy them to your desired location:

```sh
cp result/bin/tpnote* /path/to/destination
```

This project follows [Semantic Versioning].

# About

Author:

- Jens Getreu

Copyright:

- Apache 2 license or MIT license.

[Tp-Note’s user manual]: https://blog.getreu.net/projects/tp-note/tpnote--manual.html
[Download Tp-Note]: https://blog.getreu.net/projects/tp-note/index.html#distribution
[Tp-Note - Minimalistic note-taking]: https://blog.getreu.net/projects/tp-note/
[Tp-Note - Most common use cases - YouTube]: https://www.youtube.com/watch?v=ODhPytPFtYY
[Tp-Note's project page]: https://blog.getreu.net/projects/tp-note/
[Tp-Note user manual - html]: https://blog.getreu.net/projects/tp-note/tpnote--manual.html
[Tp-Note user manual - pdf]: https://blog.getreu.net/_downloads/tpnote--manual.pdf
[Tp-Note manual page - html]: https://blog.getreu.net/projects/tp-note/tpnote--manpage.html
[Tp-Note manual page - pdf]: https://blog.getreu.net/_downloads/tpnote--manpage.pdf
[Blogposts about Tp-Note]: https://blog.getreu.net/tags/tp-note/
[Tp-Note's config module documentation]: https://docs.rs/tpnote-lib/latest/tpnote_lib/config/
[tpnote]: https://crates.io/crates/tpnote
[tpnote-lib]: https://crates.io/crates/tpnote-lib
[constants in the API documentation]: https://docs.rs/tpnote-lib/latest/tpnote_lib/config/index.html#constants
[Tp-Note on Gitlab]: https://gitlab.com/getreu/tp-note
[Tp-Note on Github (mirror)]: https://github.com/getreu/tp-note
[VirusTotal]: https://www.virustotal.com/gui/home/upload
[Releases - getreu/tp-note]: https://github.com/getreu/tp-note/releases
[latest release]: https://github.com/getreu/tp-note/releases/latest
[tpnote.svg]: https://blog.getreu.net/projects/tp-note/assets/tpnote.svg
[Installation section]: https://blog.getreu.net/projects/tp-note/tpnote--manual.html#installation
[Customization section]: https://blog.getreu.net/projects/tp-note/tpnote--manpage.html#customization
[Install Rust]: https://www.rust-lang.org/tools/install
[Semantic Versioning]: https://semver.org/
