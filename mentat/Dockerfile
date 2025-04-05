FROM rust:1.75

WORKDIR /app
COPY . .

RUN cargo build --release

# Expose Actix-web port (default is 8080)
EXPOSE 8080

CMD ["./target/release/mentat", "combined.dic"]
