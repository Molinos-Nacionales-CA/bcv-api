FROM rust:1.99-slim

ENV CARGO_TERM_COLOR=always \
    RUST_BACKTRACE=1

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential \
        ca-certificates \
        curl \
        git \
        libssl-dev \
        pkg-config \
    && rm -rf /var/lib/apt/lists/*

# Reinicia el servidor cuando cambia el código, las migraciones o el entorno.
RUN cargo install cargo-watch --locked \
    && rustup component add rustfmt clippy

WORKDIR /app

EXPOSE 8000

CMD ["cargo", "watch", "--why", "--watch", "src", "--watch", "database", "--watch", "Cargo.toml", "--watch", "Cargo.lock", "--watch", ".env", "-x", "run"]
