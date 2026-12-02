#!/usr/bin/env bash

ARG_DAY="${1:-01}"
ARG_PART="${2:-1}"

ARG_DAY=$(printf "%02d\n" "$ARG_DAY")

cp main.{,bak.}rs

sed "s/{{PADDED_DAY}}/${ARG_DAY}/g" main.rs.templ | sed "s/{{PART}}/${ARG_PART}/g" >main.rs
cargo run

rm main.rs
mv main.bak.rs main.rs
