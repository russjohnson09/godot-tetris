retry() {
    local max_failures=3
    local failures=0
    local sleep_time=10
    local status
    while true; do
        if "$@"; then
            return 0
        else
            status=$?
            ((failures += 1))
            if (( failures >= max_failures )); then
                echo "command failed"
                return "$status"
            fi
            echo "command failed $failures / $max_failures sleep $sleep_time"
            sleep $sleep_time
        fi
    done
}


retry curl -f https://example.com

retry ls foo
