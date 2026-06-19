
# ─── Stage 1: planner ───
FROM lukemathwalker/cargo-chef:latest-rust-1.83 AS chef-planner
WORKDIR /app
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# ─── Stage 2: builder ───
FROM lukemathwalker/cargo-chef:latest-rust-1.83 AS chef-builder
WORKDIR /app

# 의존성 캐시 레이어
COPY --from=chef-planner /app/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json

# 소스 복사 및 빌드
COPY . .

# sqlx 오프라인 모드 (DB 없이 컴파일타임 검증)
COPY .sqlx/ .sqlx/
ENV SQLX_OFFLINE=true

RUN cargo build --release

# ─── Stage 3: runtime ───
FROM gcr.io/distroless/cc-debian12:nonroot AS runtime
WORKDIR /app

COPY --from=chef-builder /app/target/release/rustboard-api /app/rustboard-api

EXPOSE 3000
ENTRYPOINT ["/app/rustboard-api"]
