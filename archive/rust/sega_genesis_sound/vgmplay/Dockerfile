FROM debian:bookworm-slim

# libao-dev provides the missing ao/ao.h header.
# libdbus-1-dev provides dbus/dbus.h
RUN apt-get update && apt-get install -y --no-install-recommends \
    build-essential \
    git \
    zlib1g-dev \
    libao-dev \
    libdbus-1-dev \
    ca-certificates \
 && rm -rf /var/lib/apt/lists/*

RUN git clone --depth 1 https://github.com/vgmrips/vgmplay-legacy.git /src

WORKDIR /src/VGMPlay
RUN make

ENTRYPOINT ["/src/VGMPlay/vgmplay"]
