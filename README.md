# TwintailLauncher
<!-- TOC -->
* [TwintailLauncher](#twintaillauncher)
  * [About](#about)
    * [Supported games](#supported-games)
    * [Screenshots](#screenshots)
  * [Installation](#installation)
  * [Developers & Compiling](#developers--compiling)
    * [Prerequisites](#prerequisites)
    * [Building](#building)
  * [Sponsors](#sponsors)
  * [Thanks to our contributors](#thanks-to-our-contributors)
  * [Issues and contributions](#issues-and-contributions)
<!-- TOC -->

## About
Twintaillauncher is a multi-platform launcher that brings mod support, quality-of-life improvements, and advanced features to a variety of anime-styled games.<br>
TTL is an all-in-one tool for downloading, managing, and launching your favorite anime games. It’s designed with flexibility, ease of use, and customization in mind.

### Supported games
* Genshin Impact
* Honkai: StarRail
* HonkaiImpact 3rd
* ZenlessZoneZero
* Wuthering Waves
* Punishing Gray Raven
* Aether Gazer
* Arknights Endfield
* The Seven Deadly Sins: Grand Cross
* Silver Palace

### Screenshots

<details>
<summary>Windows</summary>

![Pic1](screenshots/windows/pic01.png)
![Pic2](screenshots/windows/pic02.png)
![Pic3](screenshots/windows/pic03.png)
![Pic4](screenshots/windows/pic04.png)
![Pic5](screenshots/windows/pic05.png)
![Pic6](screenshots/windows/pic06.png)
![Pic7](screenshots/windows/pic07.png)
![Pic8](screenshots/windows/pic08.png)
![Pic9](screenshots/windows/pic09.png)

</details>

<details>
<summary>Linux</summary>

![Pic1](screenshots/linux/pic01.png)
![Pic2](screenshots/linux/pic02.png)
![Pic3](screenshots/linux/pic03.png)
![Pic4](screenshots/linux/pic04.png)
![Pic5](screenshots/linux/pic05.png)
![Pic6](screenshots/linux/pic06.png)
![Pic7](screenshots/linux/pic07.png)
![Pic8](screenshots/linux/pic08.png)
![Pic9](screenshots/linux/pic09.png)
![Pic10](screenshots/linux/pic010.png)

</details>

## Installation

| Platform                            | Link                                                                                       | Note(s)                                                |
|-------------------------------------|--------------------------------------------------------------------------------------------|--------------------------------------------------------|
| Windows (x64, Stable)               | [Winget](https://wingetgui.com/apps/TwintailTeam-TTL)                                      | Installation is only supported via `winget`            |
| Linux (Flatpak, Stable)             | [Flathub](https://flathub.org/apps/app.twintaillauncher.ttl)                               | Works for all distributions                            |
| Linux (Copr, Stable)                | [Copr](https://copr.fedorainfracloud.org/coprs/tukandev/TwintailLauncher/)                 | Fedora & Fedora based distributions                    |
| Linux (Terra, Stable)               | [Terra](https://fedora.pkgs.org/43/terra/twintaillauncher-0:1.1.15-1.fc43.x86_64.rpm.html) | Fedora & Fedora based distributions                    |
| Linux (AUR, Unstable - From source) | [twintaillauncher-git](https://aur.archlinux.org/packages/twintaillauncher-git)            | Use AUR helper (`yay` / `paru`)                        |
| Linux (AUR, Stable - From source)   | [twintaillauncher](https://aur.archlinux.org/packages/twintaillauncher)                    | Use AUR helper (`yay` / `paru`)                        |
| Linux (AUR, Stable - From deb)      | [twintaillauncher-bin](https://aur.archlinux.org/packages/twintaillauncher-bin)            | Use AUR helper (`yay` / `paru`)                        |
| Linux (Nix, Stable - From deb)      | [twintaillauncher-flake](https://github.com/axioncs/twintaillauncher-flake)                | NixOS & Nix with flakes enabled                        |
| Linux (Nix, Stable - From source)   | [TwintailFlake](https://github.com/Yuna404/TwintailFlake)                                  | NixOS & Nix with flakes enabled                        |
| Linux (DEB)                         | [Download](https://github.com/TwintailTeam/TwintailLauncher/releases/latest)               | **NOT RECOMMENDED** Used for AUR & Fedora repositories |

## Developers & Compiling

### Prerequisites
* Rust (Install from [rustup](https://rustup.rs))
* Node.js (Install from [official website](https://nodejs.org/en/download))
* pnpm (Install from [official website](https://pnpm.io/installation))
* Protobuf (Install from [official website](https://protobuf.dev/installation/))
* Tauri (Follow [Tauri docs](https://tauri.app/start/prerequisites/))
* Cargo-xwin (Follow [Tauri docs](https://tauri.app/distribute/windows-installer/#experimental-build-windows-apps-on-linux-and-macos))

### Building
Install Node.js dependencies
```shell
pnpm install
```
Run for debugging
```shell
pnpm dev:tauri
```
Build for production (Current OS)
```shell
pnpm build:native
```
Build for production (Cross compile for Linux)
```shell
pnpm build:linux
```
Build for production (Cross compile for Windows)
```shell
pnpm build:windows
```
You can find built binaries in `target/release` for current os, `target/x86_64-unknown-linux-gnu` for linux cross compile and `target/x86_64-pc-windows-msvc` for windows cross compile.

## Sponsors

| Link                                              | Description          |
|---------------------------------------------------|----------------------|
| [SignPath Foundation](https://signpath.org/about) | Windows code signing |

## Thanks to our contributors

<a href="https://github.com/twintailteam/twintaillauncher/graphs/contributors">
  <img src="https://contrib.rocks/image?repo=twintailteam/twintaillauncher"  alt="contributors image"/>
</a>

## Issues and contributions
Feel free to open issues and PRs usually we try to get to everyone as fast as possible.<br>
Avoid opening multiple issues and please respect everyone's time we are all doing the work for free after all we are not required to answer and fix issues at all.

Please open pull requests against `master` branch!
