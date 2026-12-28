#!/bin/sh
set -eu

# Calamares kurulum sonrasi betigi: Debian 13 + systemd + AyazDE native oturum
if [ -d /etc/lightdm/lightdm.conf.d ] || [ -x /usr/sbin/lightdm ]; then
    mkdir -p /etc/lightdm/lightdm.conf.d
    cat << 'EOF' > /etc/lightdm/lightdm.conf.d/50-ayaz-rust.conf
[Seat:*]
user-session=ayaz-rust
EOF
    chmod 0644 /etc/lightdm/lightdm.conf.d/50-ayaz-rust.conf
fi

if [ -f /etc/systemd/system/getty@tty1.service.d/autologin.conf ]; then
    rm -f /etc/systemd/system/getty@tty1.service.d/autologin.conf
fi

if id ankora >/dev/null 2>&1; then
    usermod -L ankora >/dev/null 2>&1 || true
fi

if command -v systemctl >/dev/null 2>&1; then
    systemctl enable lightdm.service >/dev/null 2>&1 || true
    systemctl enable NetworkManager.service >/dev/null 2>&1 || true
    systemctl enable systemd-timesyncd.service >/dev/null 2>&1 || true
fi

exit 0
