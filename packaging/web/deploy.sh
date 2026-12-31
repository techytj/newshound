#!/usr/bin/env bash
# Put the web version on your own server and (re)start it there, as a user service.
# The address goes in packaging/web/local.env (not in git):
#   NEWSHOUND_WEB_HOST=my-server      NEWSHOUND_WEB_PORT=8771 (optional)
set -euo pipefail
cd "$(dirname "$0")/../.."
[ -f packaging/web/local.env ] && . packaging/web/local.env
HOST=${NEWSHOUND_WEB_HOST:?set it in packaging/web/local.env}
PORT=${NEWSHOUND_WEB_PORT:-8771}
packaging/build-web.sh >/dev/null
packaging/web/get.py target/get   # the download page, with the packages from packaging/build-all.sh
ssh "$HOST" 'mkdir -p ~/newshound-web/site ~/.config/systemd/user'
# edition.json goes last: until then, nobody is told there is something new
rsync -a --delete --delay-updates target/get/ "$HOST:newshound-web/site/get/"
rsync -a --delete --delay-updates --exclude=/edition.json --exclude=/get target/web/ "$HOST:newshound-web/site/"
rsync -a target/web/edition.json "$HOST:newshound-web/site/"
scp -q packaging/web/serve.py "$HOST:newshound-web/serve.py"
ssh "$HOST" "cat > ~/.config/systemd/user/newshound-web.service <<UNIT
[Unit]
Description=Nana's Puzzle Search (web version)
[Service]
ExecStart=/usr/bin/python3 %h/newshound-web/serve.py $PORT
Restart=always
[Install]
WantedBy=default.target
UNIT
systemctl --user daemon-reload && systemctl --user enable --now newshound-web && systemctl --user restart newshound-web"
sleep 1
curl -fsS -o /dev/null -w "http://$HOST:$PORT/ answered %{http_code}\n" "http://$HOST:$PORT/"
