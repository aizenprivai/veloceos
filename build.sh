#!/usr/bin/env bash
# =============================================================================
# VeloceOS 6.0 — AETHER · Arch Linux ISO Builder (Native Arch OR Docker/Podman)
# Produces a bootable hybrid UEFI + Legacy BIOS ISO with:
#   - VeloceOS AETHER Plymouth boot animation (Orbital Wing)
#   - KDE Plasma 6 (Wayland) + SDDM + Konsole + Dolphin + Zsh + AI-first stack
#   - Live USB LUKS encrypted persistence + Offline Btrfs/Snapper PC installer
#
# Usage:
#   sudo ./build.sh                  # Native Arch Linux host (requires archiso)
#   ./build.sh --docker              # Containerized build via Docker (any Linux/WSL2)
#   ./build.sh --podman              # Containerized build via Podman
#   sudo ./build.sh --with-aur       # Also prebuild paru + Orchis-Dark + Bibata into ISO
# =============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROFILE_DIR="${SCRIPT_DIR}/archiso"
OUT_DIR="${VELOCEOS_OUT_DIR:-${SCRIPT_DIR}/out}"
WORK_DIR="${VELOCEOS_WORK_DIR:-${SCRIPT_DIR}/work}"

USE_CONTAINER=""
WITH_AUR=0

for arg in "$@"; do
    case "$arg" in
        --docker)   USE_CONTAINER="docker" ;;
        --podman)   USE_CONTAINER="podman" ;;
        --with-aur) WITH_AUR=1 ;;
        -h|--help)
            sed -n '2,15p' "$0"
            exit 0
            ;;
        *)
            echo "ERROR: Unknown argument: $arg" >&2
            exit 1
            ;;
    esac
done

# Containerized build wrapper (works from Debian/Ubuntu/Fedora/WSL2 hosts!)
if [ -n "$USE_CONTAINER" ]; then
    if ! command -v "$USE_CONTAINER" >/dev/null 2>&1; then
        echo "ERROR: ${USE_CONTAINER} not found in PATH." >&2
        exit 1
    fi
    echo "==> Launching VeloceOS 6.0 — AETHER Arch ISO build inside ${USE_CONTAINER} (archlinux:latest)..."
    mkdir -p "$OUT_DIR"
    EXTRA_FLAGS=()
    if [ "$WITH_AUR" -eq 1 ]; then
        EXTRA_FLAGS+=(--with-aur)
    fi
    CACHE_ARGS=()
    PACMAN_CACHE="${VELOCEOS_PACMAN_CACHE:-}"
    if [ -n "$PACMAN_CACHE" ]; then
        mkdir -p "$PACMAN_CACHE"
        CACHE_ARGS+=(-v "${PACMAN_CACHE}:/var/cache/pacman/pkg")
    fi
    exec "$USE_CONTAINER" run --rm --privileged \
        -v "${SCRIPT_DIR}:/build" \
        "${CACHE_ARGS[@]}" \
        -e "VELOCEOS_WORK_DIR=/var/tmp/veloceos-work" \
        -w /build \
        archlinux:latest \
        bash -euo pipefail -c '
            pacman -Syu --noconfirm --needed archiso grub syslinux squashfs-tools libisoburn dosfstools mtools git base-devel rust python
            ./build.sh "$@"
        ' _ "${EXTRA_FLAGS[@]}"
fi

if [ "$(id -u)" -ne 0 ]; then
    echo "ERROR: Native Arch ISO builds must run as root (try: sudo ./build.sh or ./build.sh --docker)." >&2
    exit 1
fi

for cmd in mkarchiso sha256sum; do
    if ! command -v "$cmd" >/dev/null 2>&1; then
        echo "ERROR: Missing required host tool: ${cmd}" >&2
        echo "Install on Arch Linux: sudo pacman -S --needed archiso grub libisoburn dosfstools squashfs-tools" >&2
        exit 1
    fi
done

if [ ! -d "$PROFILE_DIR" ]; then
    echo "ERROR: archiso profile directory missing at ${PROFILE_DIR}" >&2
    exit 1
fi

# Stage a clean working copy of the profile so optional AUR prebuilds never dirty git
STAGED_PROFILE="$(mktemp -d /tmp/veloceos-profile.XXXXXX)"
AUR_REPO_DIR=""
cleanup() {
    rm -rf "$STAGED_PROFILE"
    if [ -n "$AUR_REPO_DIR" ] && [ -d "$AUR_REPO_DIR" ]; then
        rm -rf "$AUR_REPO_DIR"
    fi
}
trap cleanup EXIT

cp -a "${PROFILE_DIR}/." "$STAGED_PROFILE/"

# Verify centralized AETHER design tokens are in sync before building
if command -v python3 >/dev/null 2>&1 && [ -f "${SCRIPT_DIR}/design-system/generate_tokens.py" ]; then
    echo "==> Verifying AETHER design tokens sync..."
    python3 "${SCRIPT_DIR}/design-system/generate_tokens.py" --check
fi

# Compile and bundle native Rust `velo` CLI + shell completions into ISO
if command -v cargo >/dev/null 2>&1 && [ -f "${SCRIPT_DIR}/Cargo.toml" ]; then
    echo "==> Building native Rust velo CLI (release)..."
    (cd "$SCRIPT_DIR" && cargo build --release -p velo-cli)
    install -Dm755 "${SCRIPT_DIR}/target/release/velo" "${STAGED_PROFILE}/airootfs/usr/local/bin/velo"
    mkdir -p "${STAGED_PROFILE}/airootfs/usr/share/zsh/site-functions" \
             "${STAGED_PROFILE}/airootfs/usr/share/bash-completion/completions"
    "${SCRIPT_DIR}/target/release/velo" completions zsh > "${STAGED_PROFILE}/airootfs/usr/share/zsh/site-functions/_velo"
    "${SCRIPT_DIR}/target/release/velo" completions bash > "${STAGED_PROFILE}/airootfs/usr/share/bash-completion/completions/velo"
fi

# Optional: Prebuild paru-bin, orchis-theme, and bibata-cursor-theme as non-root builder user
if [ "$WITH_AUR" -eq 1 ]; then
    echo "==> [--with-aur] Building AUR packages (paru-bin, bibata-cursor-theme-bin) as non-root user..."
    AUR_REPO_DIR="$(mktemp -d /tmp/veloceos-aur-repo.XXXXXX)"
    chmod 0755 "$AUR_REPO_DIR"
    if ! id velocebuilder >/dev/null 2>&1; then
        useradd -m -s /bin/bash velocebuilder
    fi
    cat > /etc/sudoers.d/99-velocebuilder-tmp <<'EOF'
velocebuilder ALL=(ALL) NOPASSWD: /usr/bin/pacman
EOF
    chmod 0440 /etc/sudoers.d/99-velocebuilder-tmp

    for aur_pkg in paru-bin bibata-cursor-theme-bin; do
        su - velocebuilder -c "
            set -euo pipefail
            rm -rf \"\$HOME/build-${aur_pkg}\"
            git clone --depth 1 \"https://aur.archlinux.org/${aur_pkg}.git\" \"\$HOME/build-${aur_pkg}\"
            cd \"\$HOME/build-${aur_pkg}\"
            makepkg -sf --noconfirm --needed
        "
        cp /home/velocebuilder/build-"${aur_pkg}"/*.pkg.tar.* "$AUR_REPO_DIR/"
    done

    rm -f /etc/sudoers.d/99-velocebuilder-tmp
    userdel -r velocebuilder 2>/dev/null || true

    repo-add "${AUR_REPO_DIR}/veloceos-local.db.tar.gz" "${AUR_REPO_DIR}"/*.pkg.tar.*
    cat >> "${STAGED_PROFILE}/pacman.conf" <<EOF

[veloceos-local]
SigLevel = Optional TrustAll
Server = file://${AUR_REPO_DIR}
EOF
    printf '\nparu-bin\nbibata-cursor-theme-bin\n' >> "${STAGED_PROFILE}/packages.x86_64"
fi

# Clean previous work dir (archiso refuses dirty work dirs)
rm -rf "$WORK_DIR"
mkdir -p "$OUT_DIR" "$WORK_DIR"

echo "==> Building VeloceOS 6.0 — AETHER ISO with mkarchiso..."
mkarchiso -v -w "$WORK_DIR" -o "$OUT_DIR" "$STAGED_PROFILE"

# Locate newest ISO & write SHA-256 checksum
LATEST_ISO="$(find "$OUT_DIR" -maxdepth 1 -name 'veloceos-*.iso' -printf '%T@ %p\n' | sort -n | tail -n1 | cut -d' ' -f2-)"
if [ -z "$LATEST_ISO" ] || [ ! -f "$LATEST_ISO" ]; then
    echo "ERROR: mkarchiso completed but no ISO found in ${OUT_DIR}" >&2
    exit 1
fi

(
    cd "$OUT_DIR"
    sha256sum "$(basename "$LATEST_ISO")" > "$(basename "$LATEST_ISO").sha256"
)

rm -rf "$WORK_DIR"

echo ""
echo "==> VeloceOS 6.0 — AETHER ISO ready:"
echo "    ISO:    ${LATEST_ISO}"
echo "    SHA256: ${LATEST_ISO}.sha256"
