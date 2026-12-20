https://github.com/vgmrips/vgmplay-legacy

https://vgmrips.net/packs/search?q=Sonic

docker build -t vgmplay .


docker run --rm -it --device /dev/dsp \
  -v "$PWD:/music:ro" -w /music \
  vgmplay "track.vgm"