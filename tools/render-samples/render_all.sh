#!/bin/bash
NS4=/home/claude/kalvinviana/nd-4-/target/release/ns4
job(){ n=$1; v=$2; out=$(printf "raw2/rg_%03d_v%03d.wav" $n $v)
  [ -f "$out" ] || $NS4 render-patch "Program/Bank C/Royal Grand 3D.ns4p" --backup mini.ns4b --wav "$out" --note $n --velocity $v --frames 336000 --hold 264000 >/dev/null 2>&1; }
export -f job; export NS4
for n in $(seq 21 3 108); do for v in 35 65 95 127; do echo "$n $v"; done; done | xargs -P 1 -n 2 bash -c 'job "$0" "$1"'
