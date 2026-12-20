https://github.com/vgmrips/vgmplay-legacy

https://vgmrips.net/packs/search?q=Sonic

docker build -t vgmplay .


# For windows run this in powershell and not git bash
docker run --rm `
  --mount "type=bind,source=$($PWD.Path),target=/music" `
  -w /music --entrypoint /src/VGMPlay/vgm2wav `
  vgmplay "title.vgz" "title.wav"

docker run --rm `
  --mount "type=bind,source=$($PWD.Path),target=/music" `
  -w /music --entrypoint /src/VGMPlay/vgm2wav `
  vgmplay "twinkle.vgm" "twinkle.wav"


docker run --rm -it --device /dev/dsp \
  -v "$PWD:/music:ro" -w /music \
  vgmplay "track.vgm"


Chips:	SN76489 YM2612

Z80 is not listed and I don't think is necessary for the emulation.

There is some audio mixing step required but that doesn't require a full emulation on Z80. It should be trivial to mix the outputs?

