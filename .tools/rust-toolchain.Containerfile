# Toolchain-Image fuer den gepinnten cargo-Wrapper (scripts/cargo.sh).
#
# Basis ist das offizielle Rust-Image mit vollstaendigem Patch-Tag. Dieses
# Image nutzt das rustup-Profil "minimal" und enthaelt deshalb kein rustfmt
# und clippy; beide werden hier nachinstalliert, damit die verbindlichen
# Pruefungen (cargo fmt/clippy) im Container laufen koennen.
#
# Zusaetzlich ist protoc (protobuf-compiler) enthalten, damit tonic/prost
# ihren Codegen fuer das gRPC-Backend im Container ausfuehren koennen.
#
# Der Tag des erzeugten Images ist vollstaendig gepinnt:
#   localhost/calc-rust-toolchain:1.100.1
FROM docker.io/library/rust:1.100.1@sha256:df62ac7989cb1de3fe91497ed50fdb5148534baafcb75bdabef0a5f7b965f7a2

RUN rustup component add rustfmt clippy

RUN apt-get update \
    && apt-get install -y --no-install-recommends protobuf-compiler \
    && rm -rf /var/lib/apt/lists/*
