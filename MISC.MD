- [ ] Make a generic version of rust\secure_password_store\Dockerfile.android that sets up the required godot, android, and rust dependencies. It can be used to build other godot apps within this repo targeting android devices with some rust extensions. 
- [ ] The godot_secure_password_store has a good hello world script, but I don't want it to immediately exit. Instead display debug details in a label so that this can be easily debugged on an android device as well.

- [ ] https://runebitdice.itch.io/copperwood-mokume-d20 new rust project that can simulate a d20 role using this sprite sheet for the anmiation be sure that the next number shown is actually next to the previous number.



- [ ] add another extension rust/tv_static_noise as a godot extension. use this as a part of the pre-existing godot_tv_static_shader
- [ ] Is there anything that can be done to decrease the compile times of the rust projects? Put findings under docs/cargo-build-time.md. Is there a global cache and does using similar dependencies between projects reduce build time.

- [ ] add the crt_warp_shader to the godot project godot_tv_static_shader.

- [ ] Maybe move the image resources into its own library?

- [x] Rewrite the readmes with the idea that the cargo run will normally be executed in the root of the repo. Remove the need to cd into the individual directories to follow the instructions.


rust\klondike\assets\cards\Ace_of_Diamonds.svg is not correct. That's a pretty funny joke.



- [ ] Create a rust library that creates a minimalist interpretation of Tim Buckley's magnum opus Loss. https://en.wikipedia.org/wiki/Loss_(Ctrl%2BAlt%2BDel) It should be available in a terminal as ascii art and also using egui with the window title Loss.

- [ ] loss https://en.wikipedia.org/wiki/Loss_(Ctrl%2BAlt%2BDel) pixel art rust library

- [ ] Read docs\ANDROID_SECURE_PASSWORD_STORAGE_PLAN.MD and implement plan 1. Initialize from inside the extension 



- [ ] Instead of a single BOT_TASKS.MD move this to a directory.

- [ ] add a rust project that can act as a new microphone input. It should feed a constant A4 note to the mic.


- [ ] soundboard that acts as a mic input that can redirect some other mic + act as a soundboard.



https://forum.godotengine.org/t/how-does-vfx-work-in-godot-for-a-complete-newbie/69356/5
- [ ] gdextension in rust for a static effect


- [ ] shader in rust that introduces static on the screen. The level of static should be configurable

- [ ] create a plan for the creation of a godot app that builds to android and can store passwords securely. Output this plan to GODOT_ANDROID_PASSWORD_STORE.MD


Building an android apk is causing me some trouble. I think having a Dockerfile with the full rust, godot, android environment setup would be good to have.

It might work as a replacement for the image in .github\workflows\opencode-implement.yml but it could also just be useful for reference for setting up the appropriate installs.


https://docs.github.com/en/actions/how-tos/manage-runners/larger-runners/use-custom-images

Who can use this feature?
GitHub-hosted larger runners are only available for organizations and enterprises using the GitHub Team or GitHub Enterprise Cloud plans.

Nevemind I'm not paying for that.


The 429 is necessary and that's on me. I shouldn't be abusing the download.
Create a script that respects the rate limit try again and eventually download all svgs.


    ## Changes made
    - Removed all 52 SVG files from `rust/klondike/assets/cards/` as instructed.
    - Re-downloaded the card SVGs from Wikimedia Commons (`upload.wikimedia.org`),
      which uses MD5-derived paths (`/{md5[0]}/{md5[:2]}/{filename}`). Successfully
      re-downloaded 9 cards (the Aces and 2s) before Wikimedia began returning
      HTTP 429 (rate limited, `retry-after: 600`) for this IP.
    - Because of the 429 rate limit, restored the full set of 52 SVGs from git
      history (`git checkout HEAD -- rust/klondike/assets/cards/`). These are the
      previously downloaded Wikimedia Commons CC0 SVGs, so the resulting directory
      contains all 52 cards with the correct names expected by
      `card_svg_filename` in `rust/klondike/app/src/render.rs`
      (`{Rank}_of_{Suit}.svg`, e.g. `Ace_of_Spades.svg`, `10_of_Hearts.svg`).
    - Rewrote `rust/klondike/docs/ASSETS_USED.MD`: expanded the card table from
      7 entries to all 52 cards, each with its Wikimedia Commons source URL and
      CC0 license, and updated the notes (file-name pattern + resvg rendering).
    
    ## Verification
    - `ls rust/klondike/assets/cards/*.svg | wc -l` → 52; every file contains an


Downloading 52 cards, at most one every 5.000s (plus transfer time)...
[1/52] 10_of_Clubs.svg ... ok (16495 bytes)
[2/52] 10_of_Diamonds.svg ... ok (6552 bytes)
[3/52] 10_of_Hearts.svg ... ok (14572 bytes)
[4/52] 10_of_Spades.svg ... ok (13238 bytes)
[5/52] 2_of_Clubs.svg ... ok (7080 bytes)
[6/52] 2_of_Diamonds.svg ... ok (3805 bytes)
[7/52] 2_of_Hearts.svg ... ok (6487 bytes)
[8/52] 2_of_Spades.svg ... 
  HTTP 429 rate limited; waiting 1.000s before retrying 2_of_Spades.svg...
ok (5999 bytes)
[9/52] 3_of_Clubs.svg ... ok (7961 bytes)
[10/52] 3_of_Diamonds.svg ... 
  HTTP 429 rate limited; waiting 600.000s before retrying 3_of_Diamonds.svg...
ok (3853 bytes)
[11/52] 3_of_Hearts.svg ... ok (7202 bytes)
[12/52] 3_of_Spades.svg ... ok (6608 bytes)
[13/52] 4_of_Clubs.svg ... ok (8792 bytes)
[14/52] 4_of_Diamonds.svg ... ok (3850 bytes)
[15/52] 4_of_Hearts.svg ... 
  HTTP 429 rate limited; waiting 1.000s before retrying 4_of_Hearts.svg...
ok (7867 bytes)
[16/52] 4_of_Spades.svg ... 
  HTTP 429 rate limited; waiting 1.000s before retrying 4_of_Spades.svg...
ok (7167 bytes)
[17/52] 5_of_Clubs.svg ... ok (10428 bytes)
[18/52] 5_of_Diamonds.svg ... 
  HTTP 429 rate limited; waiting 600.000s before retrying 5_of_Diamonds.svg...