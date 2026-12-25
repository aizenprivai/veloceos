#!/usr/bin/env bash
# shellcheck disable=SC2034
# VeloceOS 6.0 — AETHER KDE archiso profile definition

iso_name="veloceos-aether-kde"
iso_label="VELOCEOS_60"
iso_publisher="VeloceOS <https://github.com/aizenprivai/veloceos>"
iso_application="VeloceOS 6.0 — AETHER KDE (Arch Linux Live & Install Media)"
iso_version="6.0"
install_dir="arch"
buildmodes=('iso')
bootmodes=(
    'bios.syslinux'
    'uefi.grub'
)
arch="x86_64"
pacman_conf="pacman.conf"
airootfs_image_type="squashfs"
airootfs_image_tool_options=('-comp' 'zstd' '-Xcompression-level' '12' '-b' '1M')
bootstrap_tarball_compression=('zstd' '-c' '-T0' '--auto-threads=logical' '--long' '-12')

file_permissions=(
    ["/etc/shadow"]="0:0:400"
    ["/etc/gshadow"]="0:0:400"
    ["/etc/sudoers.d/veloceos-live"]="0:0:440"
    ["/root"]="0:0:750"
    ["/root/customize_airootfs.sh"]="0:0:755"
    ["/usr/local/bin/veloce"]="0:0:755"
    ["/usr/local/bin/veloce-terminal"]="0:0:755"
    ["/usr/local/bin/veloce-about"]="0:0:755"
    ["/usr/local/bin/veloce-ai"]="0:0:755"
    ["/usr/local/bin/veloce-ai-scratchpad"]="0:0:755"
    ["/usr/local/bin/veloce-ask"]="0:0:755"
    ["/usr/local/bin/veloce-center"]="0:0:755"
    ["/usr/local/bin/veloce-cheatsheet"]="0:0:755"
    ["/usr/local/bin/veloce-clean"]="0:0:755"
    ["/usr/local/bin/veloce-clipboard"]="0:0:755"
    ["/usr/local/bin/veloce-diagnostics"]="0:0:755"
    ["/usr/local/bin/veloce-doctor"]="0:0:755"
    ["/usr/local/bin/veloce-gamemode"]="0:0:755"
    ["/usr/local/bin/veloce-info"]="0:0:755"
    ["/usr/local/bin/veloce-install"]="0:0:755"
    ["/usr/local/bin/veloce-install-engine"]="0:0:755"
    ["/usr/local/bin/veloce-install-gui"]="0:0:755"
    ["/usr/local/bin/veloce-keymap"]="0:0:755"
    ["/usr/local/bin/veloce-launcher"]="0:0:755"
    ["/usr/local/bin/veloce-llm"]="0:0:755"
    ["/usr/local/bin/veloce-new-cmd"]="0:0:755"
    ["/usr/local/bin/veloce-nightlight"]="0:0:755"
    ["/usr/local/bin/veloce-overlay"]="0:0:755"
    ["/usr/local/bin/veloce-palette"]="0:0:755"
    ["/usr/local/bin/veloce-plasma-init"]="0:0:755"
    ["/usr/local/bin/veloce-powermenu"]="0:0:755"
    ["/usr/local/bin/veloce-powerprofile"]="0:0:755"
    ["/usr/local/bin/veloce-powerwatch"]="0:0:755"
    ["/usr/local/bin/veloce-screenshot"]="0:0:755"
    ["/usr/local/bin/veloce-settings"]="0:0:755"
    ["/usr/local/bin/veloce-snapshot"]="0:0:755"
    ["/usr/local/bin/veloce-store"]="0:0:755"
    ["/usr/local/bin/veloce-update"]="0:0:755"
    ["/usr/local/bin/veloce-wallpaper"]="0:0:755"
    ["/usr/local/bin/veloce-wifi"]="0:0:755"
)
