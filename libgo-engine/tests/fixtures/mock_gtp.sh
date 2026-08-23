#!/bin/sh
# Mock GTP v2 engine for integration testing
while IFS= read -r line; do
    case "$line" in
        "protocol_version"*)
            printf "= 2\n\n"
            ;;
        "name"*)
            printf "= MockKataGo\n\n"
            ;;
        "version"*)
            printf "= 1.15.0\n\n"
            ;;
        "play "*)
            printf "=\n\n"
            ;;
        "genmove "*)
            printf "= D4\n\n"
            ;;
        "kata-analyze"*)
            printf "info move D4 visits 1500 winrate 5420 scoreLead 2.3 pv D4 Q16\n\n"
            ;;
        "quit"*)
            printf "=\n\n"
            exit 0
            ;;
        *)
            printf "? unknown command\n\n"
            ;;
    esac
done
