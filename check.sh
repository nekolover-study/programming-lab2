#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
g++ -std=c++20 -O2 C++/main.cpp -o "$work/cpp"
cargo build -q --release --manifest-path Rust/Cargo.toml --target-dir "$work/target"
verify() {
  local actual
  actual=$("$exe" "$1" <<< "$2")
  [[ "$actual" == "$3" ]] || { echo "$1: expected $3, got $actual" >&2;exit 1; }
  printf '%s %s => %s\n' "$(basename "$exe")" "$1" "$actual"
}
for exe in "$work/cpp" "$work/target/release/lab2";do
  verify brackets 'nst((u)av)t))f' 'nst((u)av)tf'
  verify brackets '))а((б)' 'а(б)'
  verify brackets '(()' '()'
  verify sets $'1 2 3\n2 3 4\n5 6\n3 4 5' '2 3 4 | 3 4 5 => 3 4 (2)'
  verify sets $'2 2 2\n4' '2 | 4 =>  (0)'
  verify pyramid $'3\n3 1\n2 2\n3 3' 5
  verify pyramid $'3\n1 1000000000\n2 1000000000\n3 1000000000' 3000000000
  verify view '8 3 10 1 6 15 4 7 12' '8 10 15 12'
  verify view '8 8 3 1' '8 3 1'
  verify fold '523456795' '1774 slot=14 value=1774'
  verify lfu '3 10 SET 5 7 SET 4 6 SET 3 5 SET 2 4 SET 1 3 GET 1 GET 2 GET 3 GET 4 GET 5' '3 4 5 -1 -1'
  verify lfu '2 7 SET 1 10 SET 2 20 GET 1 GET 1 GET 2 SET 3 30 GET 2' '10 10 20 -1'
  verify lfu '0 2 SET 1 2 GET 1' '-1'
  verify lfu '1 3 SET 1 2 SET 1 3 GET 1' '3'
  for pair in SETADD:OK SETADD:OK SET_AT:TRUE SETDEL:OK SET_AT:FALSE;do
    cmd="${pair%:*} a"
    result=$("$exe" --file "$work/set" --query "$cmd")
    [[ "$result" == "${pair#*:}" ]]
    echo "$cmd => $result"
  done
  "$exe" hash <<< 10000 > "$work/bench"
  grep -q '^Chain 10000 ' "$work/bench"
  grep -q '^Cuckoo 10000 ' "$work/bench"
done
echo "OK: all tasks in both languages"
