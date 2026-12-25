// mgba-capture — headless frame capture for a GBA ROM using libmgba.
//
// Loads a ROM into mGBA's core library (no window/GPU needed), runs it
// for a fixed number of frames at full speed, then writes a PNG of the
// last frame plus the emulator's log (which includes this game's boot
// line, printed from Rust via the `gba` crate's MgbaBufferedLogger).
//
// Build (Debian/Ubuntu: `sudo apt install libmgba-dev`):
//   cc -O2 -o mgba-capture tools/mgba-capture.c -lmgba
//
// Usage:
//   mgba-capture ROM.gba OUT.png [FRAMES] [KEYMASK[:UNTIL_FRAME]]
// e.g. to hold D-pad Down (KEYINPUT bit 7 = 0x80) for the first 400 frames:
//   mgba-capture gba_pong.gba shot.png 500 0x80:400
//
// The working 32-bit colour buffer is what the distro libmgba build
// expects (compiled without COLOR_16_BIT); a 16-bit harness segfaults
// inside mCoreTakeScreenshotVF against that build.
#include <mgba/core/core.h>
#include <mgba/core/log.h>
#include <mgba-util/vfs.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int main(int argc, char** argv) {
    setbuf(stdout, NULL);
    if (argc < 3) {
        fprintf(stderr, "usage: %s ROM.gba OUT.png [FRAMES] [KEYMASK[:UNTIL_FRAME]]\n", argv[0]);
        return 1;
    }
    int frames = argc > 3 ? atoi(argv[3]) : 240;
    uint32_t keymask = 0;
    int key_until = -1;
    if (argc > 4) {
        char* colon = strchr(argv[4], ':');
        if (colon) {
            *colon = '\0';
            key_until = atoi(colon + 1);
        }
        keymask = (uint32_t)strtoul(argv[4], NULL, 0);
    }

    // Forward mGBA logs to stdout, except the very chatty BIOS SWI trace
    // (one line per VBlankIntrWait call).
    struct mStandardLogger logger;
    struct mLogFilter filter;
    mLogFilterInit(&filter);
    filter.defaultLevels = mLOG_ALL;
    mLogFilterSet(&filter, "GBA BIOS", 0);
    mLogFilterSet(&filter, "BIOS", 0);
    mStandardLoggerInit(&logger);
    logger.d.filter = &filter;
    logger.logToStdout = true;

    struct mCore* core = mCoreFind(argv[1]);
    if (!core) { fprintf(stderr, "no core for %s\n", argv[1]); return 2; }
    if (!core->init(core)) { fprintf(stderr, "init failed\n"); return 3; }
    mCoreInitConfig(core, NULL);
    mLogSetDefaultLogger(&logger.d);

    unsigned w = 0, h = 0;
    core->desiredVideoDimensions(core, &w, &h);
    static color_t videoBuffer[240 * 160];
    core->setVideoBuffer(core, videoBuffer, w);

    if (!mCoreLoadFile(core, argv[1])) { fprintf(stderr, "loadROM failed\n"); return 4; }
    char title[64] = {0};
    core->getGameTitle(core, title);
    printf("title=%s frames_to_run=%d keymask=0x%x key_until=%d\n", title, frames, keymask, key_until);

    core->reset(core);
    for (int i = 0; i < frames; ++i) {
        if (keymask && (key_until < 0 || i < key_until)) {
            core->setKeys(core, keymask);
        } else if (keymask) {
            core->setKeys(core, 0);
        }
        core->runFrame(core);
    }
    printf("frameCounter=%u\n", core->frameCounter(core));

    struct VFile* vf = VFileOpen(argv[2], O_CREAT | O_TRUNC | O_WRONLY);
    if (!vf) { fprintf(stderr, "cannot open output\n"); return 5; }
    bool ok = mCoreTakeScreenshotVF(core, vf);
    vf->close(vf);
    printf("screenshot=%d (%s)\n", (int)ok, argv[2]);
    core->deinit(core);
    return ok ? 0 : 6;
}
