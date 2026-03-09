_blazesh_construct_prompt () {{
    local exit_code="$?"
    local jobs="$(jobs -p | grep '^\[' | wc -l | tr -d ' ')"
    PS1=$(blazesh prompt -- "$exit_code" "$jobs" {})
}}
