#!/bin/sh
# Installe capot-son (sans root) : capot fermé en mode « écran éteint seulement » → sortie son
# actuelle à 0 %, volume d'avant remis à l'ouverture (s'il n'a pas été changé entre-temps).
#   sh installer.sh              installer (casque Bluetooth jamais touché)
#   sh installer.sh --bluetooth  installer, casque Bluetooth coupé aussi
#   sh installer.sh --retirer    arrêter et désinstaller
set -e
SRC=$(dirname "$(readlink -f "$0")")
UNIT=$HOME/.config/systemd/user/capot-son.service

if [ "$1" = "--retirer" ]; then
    systemctl --user disable --now capot-son.service 2>/dev/null || true
    rm -f "$UNIT" "$HOME/.local/bin/capot-son"
    systemctl --user daemon-reload
    echo "capot-son retiré."
    exit 0
fi
opt=
[ "$1" = "--bluetooth" ] && opt=" --bluetooth"

cd "$SRC"
cargo build --release --locked
install -m 755 target/release/capot-son "$HOME/.local/bin/capot-son"

cat > "$UNIT" <<EOF
[Unit]
Description=Capot fermé sans veille : son à 0 %, remis à l'ouverture
After=graphical-session.target
PartOf=graphical-session.target

[Service]
ExecStart=%h/.local/bin/capot-son$opt
Restart=always
RestartSec=10
Nice=10

[Install]
WantedBy=graphical-session.target
EOF

systemctl --user daemon-reload
systemctl --user enable capot-son.service
systemctl --user restart capot-son.service
sleep 1
systemctl --user is-active capot-son.service
