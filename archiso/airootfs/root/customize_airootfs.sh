#!/usr/bin/env bash
# VeloceOS 6.0 — AETHER KDE · archiso airootfs customization script
# Executed inside the ISO rootfs chroot by mkarchiso.
set -euo pipefail

BUILD_LOG="/var/log/veloceos-build.log"
: > "$BUILD_LOG"

run_logged() {
    local desc="$1"
    shift
    if ! "$@" >>"$BUILD_LOG" 2>&1; then
        echo "WARN: ${desc} failed (see ${BUILD_LOG})" >&2
    fi
}

# 0. Write VeloceOS os-release (done post-pacstrap so it never conflicts with Arch 'filesystem')
cat > /usr/lib/os-release <<'EOF'
NAME="VeloceOS"
PRETTY_NAME="VeloceOS 6.0 — AETHER KDE (Arch Linux)"
ID=veloceos
ID_LIKE=arch
BUILD_ID=6.0-aether-kde
ANSI_COLOR="38;2;16;52;166"
HOME_URL="https://aizenprivai.github.io/veloceos/"
DOCUMENTATION_URL="https://github.com/aizenprivai/veloceos"
LOGO=veloceos
EOF

# 1. Locales & Timezone (FR AZERTY + EN US)
sed -i 's/^# *fr_FR.UTF-8 UTF-8/fr_FR.UTF-8 UTF-8/' /etc/locale.gen
sed -i 's/^# *en_US.UTF-8 UTF-8/en_US.UTF-8 UTF-8/' /etc/locale.gen
locale-gen >>"$BUILD_LOG" 2>&1
ln -sf /usr/share/zoneinfo/Europe/Paris /etc/localtime

# 2. Ensure standard groups & create passwordless 'live' user with Zsh
for grp in wheel audio video render storage power network lp docker; do
    groupadd -f "$grp"
done

if ! id live >/dev/null 2>&1; then
    useradd -m -s /usr/bin/zsh -G wheel,audio,video,render,storage,power,network,lp,docker live
fi
passwd -d live >>"$BUILD_LOG" 2>&1
cp -a /etc/skel/. /home/live/
chown -R live:live /home/live

# Live-only passwordless sudo (strictly deleted by the PC installer)
cat > /etc/sudoers.d/veloceos-live <<'EOF'
live ALL=(ALL:ALL) NOPASSWD: ALL
EOF
chmod 0440 /etc/sudoers.d/veloceos-live

# Standard wheel sudo for installed systems
cat > /etc/sudoers.d/10-wheel <<'EOF'
%wheel ALL=(ALL:ALL) ALL
EOF
chmod 0440 /etc/sudoers.d/10-wheel

# 3. Theme & cursor fallback detection (prefers Breeze/adw-gtk3-dark & Bibata if present)
GTK_PICK="Breeze"
if [ -d /usr/share/themes/adw-gtk3-dark ]; then
    GTK_PICK="adw-gtk3-dark"
fi
for f in /etc/skel/.config/gtk-3.0/settings.ini /etc/skel/.config/gtk-4.0/settings.ini \
         /home/live/.config/gtk-3.0/settings.ini /home/live/.config/gtk-4.0/settings.ini; do
    if [ -f "$f" ]; then
        sed -i "s/__VELOCEOS_GTK_THEME__/${GTK_PICK}/g" "$f"
    fi
done

CURSOR_PICK="breeze_cursors"
if [ -d /usr/share/icons/Bibata-Modern-Ice ]; then
    CURSOR_PICK="Bibata-Modern-Ice"
fi
for f in /etc/skel/.config/gtk-3.0/settings.ini /etc/skel/.config/gtk-4.0/settings.ini \
         /home/live/.config/gtk-3.0/settings.ini /home/live/.config/gtk-4.0/settings.ini \
         /etc/skel/.config/kcminputrc /home/live/.config/kcminputrc \
         /etc/sddm.conf.d/10-veloceos-live.conf /etc/sddm.conf.d/10-veloceos.conf.installed; do
    if [ -f "$f" ]; then
        sed -i "s/__VELOCEOS_CURSOR_THEME__/${CURSOR_PICK}/g" "$f"
    fi
done

# 4. Pre-configure Flathub remote
run_logged "flathub remote" flatpak remote-add --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo

# 5. Enable UFW firewall offline (never mutate host netfilter)
if [ -f /etc/ufw/ufw.conf ]; then
    sed -i 's/^ENABLED=.*/ENABLED=yes/' /etc/ufw/ufw.conf
fi
if [ -f /etc/default/ufw ]; then
    sed -i 's/^DEFAULT_INPUT_POLICY=.*/DEFAULT_INPUT_POLICY="DROP"/' /etc/default/ufw
    sed -i 's/^DEFAULT_OUTPUT_POLICY=.*/DEFAULT_OUTPUT_POLICY="ACCEPT"/' /etc/default/ufw
fi

# 6. Enable core systemd services (SDDM replaces greetd)
for svc in \
    sddm.service \
    NetworkManager.service \
    iwd.service \
    bluetooth.service \
    cups.service \
    ufw.service \
    earlyoom.service \
    power-profiles-daemon.service \
    systemd-timesyncd.service \
    docker.socket \
    pacman-init.service \
    veloceos-live-record.service \
    paccache.timer; do
    run_logged "enable ${svc}" systemctl enable "$svc"
done
run_logged "disable NetworkManager-wait-online" systemctl disable NetworkManager-wait-online.service
systemctl set-default graphical.target >>"$BUILD_LOG" 2>&1 || true

# 7. Set VeloceOS AETHER Plymouth theme cleanly
if command -v plymouth-set-default-theme >/dev/null 2>&1 && [ -d /usr/share/plymouth/themes/veloce-aether ]; then
    run_logged "plymouth theme" plymouth-set-default-theme veloce-aether
fi

# 8. Never leak host /etc/resolv.conf symlink (arch-chroot bind-mounts it during chroot and unmounts on exit)
if ! mountpoint -q /etc/resolv.conf 2>/dev/null; then
    rm -f /etc/resolv.conf
    printf '# Managed dynamically at runtime by NetworkManager\n' > /etc/resolv.conf
fi

# 9. Clean machine-id & caches
truncate -s 0 /etc/machine-id
rm -f /var/lib/dbus/machine-id
