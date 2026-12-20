FROM debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    git \
    zlib1g-dev \
    ca-certificates \
 && rm -rf /var/lib/apt/lists/*

RUN git clone --depth 1 https://github.com/vgmrips/vgmplay-legacy.git /src

WORKDIR /src/VGMPlay
RUN make

ENTRYPOINT ["./VGMPlay"]