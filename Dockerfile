FROM rust:latest

WORKDIR /filler

# Copy your bot source and build it
COPY . .
RUN cargo build --release

# The compiled bot will be at /filler/target/release/filler
CMD ["/bin/bash"]