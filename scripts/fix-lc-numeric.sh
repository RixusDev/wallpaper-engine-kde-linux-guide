#!/usr/bin/env bash
set -euo pipefail

DROPIN_DIR="${HOME}/.config/systemd/user/plasma-plasmashell.service.d"
mkdir -p "$DROPIN_DIR"

cat > "${DROPIN_DIR}/lc_numeric.conf" <<'EOF'
[Service]
Environment=LC_NUMERIC=C
EOF

systemctl --user daemon-reload
systemctl --user restart plasma-plasmashell.service

echo "LC_NUMERIC=C aplicado ao plasma-plasmashell.service e Plasma reiniciado."
