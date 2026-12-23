#!/usr/bin/env bash
# shellcheck disable=SC2034
# VeloceOS -> VeloceOS 6.0 — AETHER archiso profile definition

iso_name="veloceos-aether"
iso_label="VELOCEOS_60"
iso_publisher="VeloceOS <https://github.com/aizenprivai/sootheos>"
iso_application="VeloceOS 6.0 — AETHER (Arch Linux Live & Install Media)"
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
    ["/usr/local/bin/quick-ai"]="0:0:755"
    ["/usr/local/bin/quick-ai-scratchpad"]="0:0:755"
    ["/usr/local/bin/quick-ask"]="0:0:755"
    ["/usr/local/bin/quick-autostart"]="0:0:755"
    ["/usr/local/bin/quick-cheatsheet"]="0:0:755"
    ["/usr/local/bin/quick-clean"]="0:0:755"
    ["/usr/local/bin/quick-clipboard"]="0:0:755"
    ["/usr/local/bin/quick-doctor"]="0:0:755"
    ["/usr/local/bin/quick-gamemode"]="0:0:755"
    ["/usr/local/bin/quick-info"]="0:0:755"
    ["/usr/local/bin/quick-install"]="0:0:755"
    ["/usr/local/bin/quick-install-engine"]="0:0:755"
    ["/usr/local/bin/quick-install-gui"]="0:0:755"
    ["/usr/local/bin/quick-keymap"]="0:0:755"
    ["/usr/local/bin/quick-launcher"]="0:0:755"
    ["/usr/local/bin/quick-llm"]="0:0:755"
    ["/usr/local/bin/quick-new-cmd"]="0:0:755"
    ["/usr/local/bin/quick-nightlight"]="0:0:755"
    ["/usr/local/bin/quick-osd"]="0:0:755"
    ["/usr/local/bin/quick-powermenu"]="0:0:755"
    ["/usr/local/bin/quick-powerprofile"]="0:0:755"
    ["/usr/local/bin/quick-powerwatch"]="0:0:755"
    ["/usr/local/bin/quick-screenshot"]="0:0:755"
    ["/usr/local/bin/quick-session"]="0:0:755"
    ["/usr/local/bin/quick-settings"]="0:0:755"
    ["/usr/local/bin/quick-snapshot"]="0:0:755"
    ["/usr/local/bin/quick-store"]="0:0:755"
    ["/usr/local/bin/quick-update"]="0:0:755"
    ["/usr/local/bin/quick-wallpaper"]="0:0:755"
    ["/usr/local/bin/quick-waybar-ai"]="0:0:755"
    ["/usr/local/bin/quick-wifi"]="0:0:755"
    ["/etc/skel/.config/labwc/autostart"]="0:0:755"
)
