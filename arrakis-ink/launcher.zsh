#!/bin/zsh
# Standalone Arrakis server for the VioletOS browser.
emulate -L zsh
set -e
runner="$(command -v node || true)"
if [[ -z "$runner" ]]; then
  for tool in /opt/homebrew/bin/node /usr/local/bin/node "$HOME"/.nvm/versions/node/*/bin/node(NOn) "$HOME"/.volta/bin/node; do
    if [[ -x "$tool" ]]; then runner="$tool"; break; fi
  done
fi
if [[ -z "$runner" ]]; then
  echo "Arrakis needs Node.js 18 or newer on this Mac."
  exit 1
fi
exec "$runner" - <<'ARRAKIS_LOCAL_SERVER'
__SERVER__
ARRAKIS_LOCAL_SERVER
