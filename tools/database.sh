#!/bin/sh
# Database for local tests, kept in the `.postgres` folder of the project.
# It does not touch any other PostgreSQL database of this computer.
set -eu

cd "$(dirname "$0")/.."
folder=.postgres
port=4701
export LC_ALL=C

case "${1:-}" in
start)
    if [ ! -d "$folder" ]; then
        initdb --username=drago --auth=trust --encoding=UTF8 --locale=C \
            --pgdata="$folder" >/dev/null
    fi
    # Only programs on this computer can connect.
    pg_ctl start --wait --pgdata="$folder" --log="$folder/log.txt" \
        --options="-p $port -c listen_addresses=127.0.0.1 -c unix_socket_directories=''" \
        >/dev/null
    echo "export DATABASE_URL=postgres://drago@127.0.0.1:$port/postgres"
    ;;
stop)
    pg_ctl stop --pgdata="$folder"
    ;;
*)
    echo "uso: tools/database.sh start|stop" >&2
    exit 1
    ;;
esac
