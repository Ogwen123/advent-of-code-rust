#!/bin/bash

# Print the folder in $1 with the highest numeric name
latest() {
  for d in "$1"/*/; do
    n=$(basename "$d")
    [[ $n =~ ^[0-9]+$ ]] && echo "$n"
  done | sort -n | tail -n 1
}

first=$(latest .)
if [ -z "$first" ]; then
  echo "No numbered folders found"
  exit 1
fi

second=$(latest "./$first")
if [ -z "$second" ]; then
  echo "No numbered folders found in $first"
  exit 1
fi

set -- "$first" "$((10#$second + 1))"     # now $1 and $2 hold the folder names

mkdir -p "./$1/$2"
cp ./template.rs "./$1/$2/main.rs"
touch "./$1/$2/input.txt"
touch "./$1/$2/test.txt"

echo "Created $1 day $2"

./cargo.sh