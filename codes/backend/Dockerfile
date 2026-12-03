# backrust. Build context is the repository root (the backend depends on codes/engine).
# Dokploy: Dockerfile path codes/backend/Dockerfile, context path ".", build stage "runtime".
# No stage connects to a database. The code uses runtime queries only.

FROM rust:1.100.0-slim-trixie AS chef
# cargo-chef 0.1.78 (crates.io, checked 2026-11-29). Pinned and locked.
RUN cargo install cargo-chef --version 0.1.78 --locked
WORKDIR /app

FROM chef AS planner
COPY Cargo.toml Cargo.lock ./
COPY codes/engine codes/engine
COPY codes/backend codes/backend
RUN cargo chef prepare --recipe-path recipe.json

# Tests. Used by docker compose (profile "tools"). Dependencies are cached in their own layer.
FROM chef AS test
COPY --from=planner /app/recipe.json recipe.json
RUN cargo chef cook --locked --tests --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY codes/engine codes/engine
COPY codes/backend codes/backend
# Data files that the engine tests read (letters.csv equality test, lexicon measurement).
COPY resources/lontara-letters/letters.csv resources/lontara-letters/letters.csv
COPY resources/lexicon/lexicon.jsonl resources/lexicon/lexicon.jsonl
# The pages of volume 1 (supplied by the owner): the validator tests read the real files and scans.
COPY resources/manuscript/vol1 resources/manuscript/vol1
# The syllable clips and their manifest (supplied by the owner): the letters tests read the real folder.
COPY resources/lontara-letters/audio_manifest.csv resources/lontara-letters/audio_manifest.csv
COPY resources/lontara-letters/audio resources/lontara-letters/audio
CMD ["cargo", "test", "--locked", "-p", "lagaligo-backend"]

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Dependency layer: cached until Cargo.toml or Cargo.lock change.
RUN cargo chef cook --locked --release --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY codes/engine codes/engine
COPY codes/backend codes/backend
RUN cargo build --locked --release -p lagaligo-backend

# Reads the deployed commit from the repository data in the build context. Small stage, so the
# heavy Rust layers above stay cached. .dockerignore lets only .git/HEAD, .git/refs and
# .git/packed-refs into the context. The glob ".git*" also matches .gitignore, so the COPY
# does not fail when the context has no .git directory.
FROM debian:trixie-slim AS buildid
COPY codes/backend/build-id.sh /build-id.sh
COPY .git* /srcgit/
RUN sh /build-id.sh /srcgit /build_id_out || true; touch /build_id_out

FROM debian:trixie-slim AS runtime
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin app
WORKDIR /app
COPY --from=builder /app/target/release/lagaligo-backend /app/lagaligo-backend
COPY --from=builder /app/target/release/import_lexicon /app/import_lexicon
COPY --from=buildid /build_id_out /app/build_id
# The lexicon (prepared material, read only). The import is safe to run again, so it runs at every start.
COPY resources/lexicon/lexicon.jsonl /app/data/lexicon.jsonl
# The 184 pages of volume 1 with their scans (supplied by the owner, 84 MB). The backend validates them at start and reads a
# scan from disk when it is asked for. Dokploy Watch Paths of backrust must also have resources/manuscript/**.
COPY resources/manuscript/vol1/ /app/data/manuscript/
COPY codes/backend/data/verses-en/ /app/data/verses-en/
# Optional override. Normally empty: the backend then reads /app/build_id (written above).
# The syllable clips (138 files, 10.7 MB) and their manifest, for the letters and sounds page. The backend checks every clip
# against the SHA-256 of the manifest at start. Dokploy Watch Paths of backrust must also have resources/lontara-letters/**.
COPY resources/lontara-letters/audio_manifest.csv /app/data/letters/audio_manifest.csv
COPY resources/lontara-letters/audio /app/data/letters/audio
ARG BUILD_ID=
ENV BUILD_ID=${BUILD_ID} PORT=8080 LEXICON_AUTO_IMPORT=true MANUSCRIPT_DIR=/app/data/manuscript LETTERS_DIR=/app/data/letters
USER app
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=5s --start-period=20s --retries=3 \
  CMD ["/app/lagaligo-backend", "healthcheck"]
CMD ["/app/lagaligo-backend"]
