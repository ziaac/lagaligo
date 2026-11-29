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
RUN cargo chef cook --tests --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY codes/engine codes/engine
COPY codes/backend codes/backend
CMD ["cargo", "test", "-p", "lagaligo-backend"]

FROM chef AS builder
COPY --from=planner /app/recipe.json recipe.json
# Dependency layer: cached until Cargo.toml or Cargo.lock change.
RUN cargo chef cook --release --recipe-path recipe.json
COPY Cargo.toml Cargo.lock ./
COPY codes/engine codes/engine
COPY codes/backend codes/backend
RUN cargo build --release -p lagaligo-backend

FROM debian:trixie-slim AS runtime
RUN useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin app
WORKDIR /app
COPY --from=builder /app/target/release/lagaligo-backend /app/lagaligo-backend
# BUILD_ID is not a secret. Dokploy passes it as a build argument (the commit short SHA).
ARG BUILD_ID=dev
ENV BUILD_ID=${BUILD_ID} PORT=8080
USER app
EXPOSE 8080
HEALTHCHECK --interval=15s --timeout=5s --start-period=20s --retries=3 \
  CMD ["/app/lagaligo-backend", "healthcheck"]
CMD ["/app/lagaligo-backend"]
