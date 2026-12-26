pi_scripts_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"

for pi_script in "$pi_scripts_dir"/pi-*; do
    if [[ -f "$pi_script" && -x "$pi_script" && "$pi_script" != "$pi_scripts_dir/pi-aliases.sh" ]]; then
        alias "$(basename -- "$pi_script")"="$pi_script"
    fi
done

unset pi_script pi_scripts_dir
