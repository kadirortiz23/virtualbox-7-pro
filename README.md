<h1 align="center">Virtualbox 7 Pro - Desktop Hypervisor and VM Manager on Windows 10/11</h1>

<p align="center"><i>Virtualbox 7 Pro runs isolated guest operating systems on a single Windows desktop for developers, QA engineers and sysadmins who need disposable test beds and lab-grade snapshots. This page documents requirements, configuration paths, comparison of virtualization engines, shortcut bindings, CLI flags and fixes for common Windows hosts.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-1668b0?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Virtualbox 7 Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://kadirortiz23.github.io/virtualbox-7-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Virtualbox 7 Pro is the desktop hypervisor layer that lets a Windows 10 or 11 host boot x86, x86_64 and selected ARM guests with hardware-assisted virtualisation. The build ships the GUI frontend, the VBoxManage control layer and the guest additions ISO.

### What It Does

It allocates host CPU, memory, disk and network devices to isolated guests through the VirtualBox Hypervisor (VMM), exposes shared folders, USB passthrough and clipboard channels to the guest, and snapshots the full VM state for rollback.

### Who It Is For

Developers who need reproducible Linux test environments, QA teams running legacy Windows builds, sysadmins rehearsing server upgrades and power users exploring alternative operating systems all rely on guest isolation rather than dual-boot.

### What Ships in the Build

The Windows package includes the VirtualBox Manager GUI, VBoxManage CLI, VBoxHeadless, the Extension Pack integration hooks, the Guest Additions ISO and host-only network drivers.

## Requirements

| Spec | Minimum | Recommended |
| --- | --- | --- |
| OS | Windows 10 21H2 (64-bit) | Windows 11 23H2 (64-bit) |
| CPU | 64-bit x86 with VT-x or AMD-V, 2 cores | 8 cores with nested paging |
| RAM | 4 GB host | 16 GB host with 8 GB assignable to guests |
| GPU or display | 1024x768 host desktop | DirectX 11 class GPU for 3D acceleration |
| Storage | 2 GB for binaries plus guest disk | SSD with 40 GB free per guest |
| Virtualisation support | VT-x or AMD-V enabled in firmware | IOMMU and nested virtualisation enabled |

## Key Features

* **Hardware-assisted guests** , run 64-bit Linux, Windows and BSD guests at near-native CPU speed using VT-x or AMD-V.
* **Snapshots and state save** , capture full disk, memory and device state and roll a guest back in seconds.
* **VBoxManage scripting** , define, start, clone and export VMs through one CLI binary for CI pipelines.
* **Shared folders and clipboard** , mount host directories inside guests and pass text through a bidirectional clipboard channel.
* **USB and PCI passthrough** , hand physical USB devices or controllers to a guest for driver and firmware testing.
* **Host-only and NAT networking** , build isolated lab networks or bridge guests directly onto the LAN.
* **Guest Additions** , install paravirtual drivers for 3D acceleration, seamless windows and dynamic resolution.
* **Extension Pack integration** , enable USB 3.0, VRDP and disk encryption on top of the base hypervisor.

## Configuration

### Configuration files and folders

| Path | Purpose |
| --- | --- |
| `%USERPROFILE%\.VirtualBox\VirtualBox.xml` | Global settings: VM library, device lists, update channel |
| `%USERPROFILE%\.VirtualBox\VMs\<name>\<name>.vbox` | Per-VM XML definition: hardware, snapshots, network |
| `%USERPROFILE%\.VirtualBox\VMs\<name>\Snapshots\` | Snapshot metadata and diff disk references |
| `%USERPROFILE%\.VirtualBox\VBoxSVC.log` | VirtualBox service log for startup and API errors |
| `%APPDATA%\VirtualBox\` | Per-user GUI preferences and window state |
| `%PROGRAMDATA%\Oracle\VirtualBox\` | Host-only network drivers, Extension Pack install artefacts |

### Key settings

| Setting | Default | Notes |
| --- | --- | --- |
| Host key (release mouse) | Right Ctrl | Change in File > Preferences > Input |
| Update channel | Stable | Switch to Maintenance for LTS-only patches |
| VRAM per guest | 16 MB | Raise to 128 MB for 3D acceleration |
| Nested paging | Enabled | Disable only for legacy 32-bit guests |
| Paravirtualisation provider | None | Set to KVM or Hyper-V for Linux guests |
| Log level | Normal | Raise to Verbose for VBoxSVC diagnostics |
| Telemetry / usage reporting | Off | Never sent by default in Windows builds |

## Engine Comparison

| Execution mode | Startup latency | Host RAM floor | Snapshots | Best for |
| --- | --- | --- | --- | --- |
| Full virtualisation (VT-x/AMD-V) | 1 to 3 s | 2 GB | Yes | General Windows and Linux guests |
| Nested virtualisation | 4 to 8 s | 4 GB | Yes | Testing Hyper-V or KVM inside guest |
| VBoxHeadless (no GUI) | <1 s | 512 MB | Yes | CI runners and remote servers |
| Paravirtualised (KVM back end) | 2 to 4 s | 1 GB | Yes | Linux guests needing low I/O tax |

## Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Release mouse and keyboard to host | Right Ctrl |
| Send Ctrl+Alt+Del to guest | Right Ctrl + Del |
| Toggle full screen | Right Ctrl + F |
| Toggle seamless mode | Right Ctrl + L |
| Take snapshot | Right Ctrl + T |
| Pause guest | Right Ctrl + P |
| Reset guest | Right Ctrl + R |
| Open VM settings dialog | Right Ctrl + S |
| Switch to next running VM | Right Ctrl + Right |
| Copy from guest clipboard | Ctrl + C (with Guest Additions) |

## Command-Line Options

| Flag | Argument | Purpose |
| --- | --- | --- |
| `--startvm` | VM name or UUID | Boot a registered VM directly from VBoxManage |
| `--vrde` | `on` / `off` | Enable or disable VRDP remote display at boot |
| `--type` | `gui` / `headless` / `sdl` | Choose frontend for the started session |
| `--ostype` | OS identifier (e.g. `Ubuntu_64`) | Set guest type at registration |
| `--memory` | MB value | Assign RAM to a VM |
| `--cpus` | 1 to host core count | Set vCPU count |
| `--nic1` | `nat` / `hostonly` / `bridged` | Configure primary network adapter mode |
| `--snapshot` | `take` / `restore` / `delete` | Manage snapshot states from CLI |

```bash
VBoxManage startvm "Ubuntu-Test" --type headless --vrde on
```

| Exit Code | Meaning |
| --- | --- |
| 0 | Command succeeded |
| 1 | Generic error, check VBoxSVC.log |
| 2 | Invalid VM name or UUID |
| 3 | VM already running or locked |
| 127 | VBoxManage binary not on PATH |

## Troubleshooting

### VT-x or AMD-V is not available

VBoxManage and the GUI refuse to boot 64-bit guests and report that hardware virtualisation is disabled.

1. Reboot into firmware setup and enable Intel VT-x or AMD Virtualization.
2. Disable Windows Hyper-V, Memory Integrity and Core Isolation which claim the VT-x token.
3. Run `bcdedit /set hypervisorlaunchtype off` in an elevated command prompt and reboot.
4. Confirm with `VBoxManage list hostinfo` that VT-x or AMD-V shows as enabled.

### Guest additions do not install on Linux

The VBoxLinuxAdditions.run script fails on kernel module compile against newer kernels.

1. Inside the guest install `build-essential`, `dkms` and matching `linux-headers-$(uname -r)`.
2. Mount the Guest Additions ISO via Devices > Insert Guest Additions CD image.
3. Run `sudo sh ./VBoxLinuxAdditions.run --nox11` and read the `vboxadd-setup.log`.
4. Rebuild modules with `sudo /sbin/rcvboxadd setup` after any kernel upgrade.

### Shared folders invisible or stale

Windows host shares mounted in the guest stop updating after the host path moves.

1. Confirm the shared folder is enabled in VM settings > Shared Folders with auto-mount.
2. In the guest add the user to the `vboxsf` group: `sudo usermod -aG vboxsf $USER`.
3. Remount inside the guest with `sudo mount -t vboxsf <share> /mnt/<share>`.
4. If the host path was renamed, delete and re-add the definition, then restart the VM.

### VBoxSVC high CPU or hung at 25 percent

The VirtualBox service stalls on startup and the GUI reports the headless server is not reachable.

1. Open Task Manager and end `VBoxSVC.exe`, `VBoxHeadless.exe` and `VirtualBox.exe`.
2. Rename `%USERPROFILE%\.VirtualBox` to force a clean settings rebuild.
3. Run the VirtualBox installer with Repair to re-register the kernel drivers.
4. Re-register guests with `VBoxManage registervm <path>\<name>.vbox`.

## FAQ

### Why does 64-bit guest mode disappear after a Windows Update?

Windows Update sometimes re-enables Memory Integrity, which locks the VT-x token and forces VirtualBox into 32-bit-only mode. Disable Core Isolation under Windows Security, reboot, then confirm with `VBoxManage list hostinfo`.

### Can a VirtualBox guest be moved to another Windows host intact?

Yes. Use File > Export Appliance to build an OVA, or copy the `.vbox` file plus the VDI disks while the VM is powered off, then run `VBoxManage registervm` on the target host. Disk UUID conflicts require `VBoxManage internalcommands sethduuid`.

### How do I reach a headless guest from another machine on the LAN?

Start the VM with `--type headless --vrde on` and connect through an RDP client to the host on port 3389 by default. Adjust the port with `VBoxManage modifyvm <vm> --vrdeport 5000` when 3389 is already bound.

## Notes

VirtualBox is a trademark of Oracle Corporation. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. This page documents behaviour of the VirtualBox 7 Pro Windows build only; features, defaults and CLI flags vary between releases and platform packages.