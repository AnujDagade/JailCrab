#!/usr/bin/env bash
if sudo -n true 2>/dev/null; then
    exec sudo /home/drcool/.cargo/bin/rust-gdb "$@"
else
    exec pkexec /home/drcool/.cargo/bin/rust-gdb "$@"
fi
