# Both services come from this file: --build-arg BIN=web or BIN=search
FROM docker.io/library/rust:alpine AS build
WORKDIR /src
COPY . .
RUN cargo test --release --locked && cargo build --release --locked

FROM scratch
ARG BIN
COPY --from=build /src/target/release/$BIN /server
USER 10001
EXPOSE 8080
ENTRYPOINT ["/server"]
