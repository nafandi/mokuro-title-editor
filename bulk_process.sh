#!/bin/bash
if [ -z $1 ]; then
    echo usage "bulk_process.sh (folder)"
    exit 1
fi
for manga in $1/*; do ./target/debug/MokuroTitleEditor "$manga"; done
