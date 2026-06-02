#!/bin/bash
# Privileged proxy helper - runs apt/snap operations in a single pkexec call
# Usage: proxy-helper.sh <host> <port> <proto> <component:on|off> ...
# Example: proxy-helper.sh 10.211.55.2 7890 http apt:on snap:on

HOST="$1"
PORT="$2"
PROTO="$3"
shift 3

# Validate HOST: must be a valid IP or hostname (alphanumeric, dots, dashes)
if ! echo "$HOST" | grep -qE '^[a-zA-Z0-9._-]+$'; then
    echo "Invalid host: $HOST" >&2
    exit 1
fi

# Validate PORT: must be a number between 1 and 65535
if ! echo "$PORT" | grep -qE '^[0-9]+$' || [ "$PORT" -lt 1 ] || [ "$PORT" -gt 65535 ]; then
    echo "Invalid port: $PORT" >&2
    exit 1
fi

RC=0

for arg in "$@"; do
    COMPONENT="${arg%%:*}"
    ACTION="${arg##*:}"

    case "$COMPONENT" in
        apt)
            if [ "$ACTION" = "on" ]; then
                cat > /etc/apt/apt.conf.d/99proxy <<EOF
Acquire::http::Proxy "http://${HOST}:${PORT}";
Acquire::https::Proxy "http://${HOST}:${PORT}";
EOF
            else
                rm -f /etc/apt/apt.conf.d/99proxy
            fi
            ;;
        snap)
            export PATH="/usr/bin:/usr/sbin:/snap/bin:$PATH"
            if [ "$ACTION" = "on" ]; then
                snap set system proxy.http="http://${HOST}:${PORT}" 2>&1 || true
                snap set system proxy.https="http://${HOST}:${PORT}" 2>&1 || true
            else
                snap unset system proxy.http 2>&1 || true
                snap unset system proxy.https 2>&1 || true
            fi
            ;;
        *)
            echo "Unknown component: $COMPONENT" >&2
            RC=1
            ;;
    esac
done

exit $RC
