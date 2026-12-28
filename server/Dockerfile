# syntax=docker/dockerfile:1
#
# NOTE: this should be built from the server/ subdirectory of `svix-webhooks`
# with `docker build .`

# Using https://github.com/LukeMathWalker/cargo-chef for better layer caching

FROM cgr.dev/chainguard/wolfi-base@sha256:37b0731176b66bf79b928f00b7f0c650d18c633a862ac6b131eef58d2072e709 AS base
SHELL ["/bin/sh", "-eux", "-o", "pipefail", "-c"]

RUN <<EOF
    mkdir -p /app
    addgroup -g 1000 appgroup
    adduser -h /home/appuser -G appgroup -u 1000 -D appuser
    chown -R appuser: /app
EOF

WORKDIR /app

# Base image for planner and build
FROM base AS chef
SHELL ["/bin/sh", "-eux", "-o", "pipefail", "-c"]

RUN --mount=target=/var/cache/apk,type=cache,sharing=locked <<EOF
    apk update
    apk add \
        build-base~1 \
        cmake~4 \
        git~2 \
        make~4 \
        openssl-4.0-dev~4.0 \
        rust~1.100.1 \
        zlib-dev~1.3 \
        zstd-dev~1.6
EOF

RUN cargo install --root /usr/local --locked cargo-chef

# Build plan environment
FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# Build environment
FROM chef AS build
SHELL ["/bin/sh", "-eux", "-c"]

COPY --from=planner /app/recipe.json recipe.json

# Build as non-root for safety
USER 1000:1000

# Build dependencies - this is the caching Docker layer
RUN cargo chef cook --release --package svix-server --bin svix-server --recipe-path recipe.json

# Build the server
COPY . .

ARG WRITE_EXECUTABLE_METADATA="1"
RUN cargo build --release --package svix-server --bin svix-server --frozen

# Production
FROM base AS prod
SHELL ["/bin/sh", "-eux", "-c"]

RUN --mount=target=/var/cache/apk,type=cache,sharing=locked --mount=target=/tmp,type=cache,sharing=locked <<EOF
    apk update
    apk add \
        ca-certificates~20260909-r3 \
        openssl~4 \
        tini~0.19 \
        bash~5
    update-ca-certificates
EOF

USER 1001
EXPOSE 8071

COPY --chown=root:root --chmod=755 --from=build /app/target/release/svix-server /usr/local/bin/svix-server
COPY --chown=root:root --chmod=755 ./scripts/launch-svix-server /usr/local/bin/launch-svix-server

LABEL org.opencontainers.image.authors="support@svix.com" \
      org.opencontainers.image.url="https://www.svix.com" \
      org.opencontainers.image.documentation="https://docs.svix.com" \
      org.opencontainers.image.description="The Svix webhooks service, server component (OSS build)" \
      org.opencontainers.image.title="svix-webhooks, server, oss" \
      org.opencontainers.image.vendor="Svix" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.base.name="cgr.dev/chainguard/wolfi-base"

ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["/usr/local/bin/launch-svix-server"]
