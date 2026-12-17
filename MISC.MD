Anything in this repo may be confused for instructions. The name IMPLEMENT.MD is confusing because I'm asking it to implement changes.


Slack token is set. So send-slack-message may work. Let me test it later.

Plan:
1. Check the task list in BOT_TASKS.MD (only one task).
2. Communicate steps via slack message: "About to remove hello2.md" etc.
3. Remove hello2.md: `git rm hello2.md` (or rm + git add).
4. Commit with summary: e.g., `git commit -m "Remove hello2.md"`. Note hooks: post-commit will push to origin and send slack message "Pushed commit: ...". Push may fail due to network, but let's see. Actually post-commit hook: `git push origin "HEAD:$branch"` then sends slack. If push fails, hook exits non-zero (set -euo pipefail) — but commit already exists. The push might work since credentials exist.

Wait, but the hook pushes to origin. That's the design ("I commit it in that same job and push it up"). Let me check if push works.

Also, per IMPLEMENT.md: "Update the checklist itself as a separate commit only after the first commit succeeds." So:
- Commit 1: remove hello2.md (git rm).
- Commit 2: update BOT_TASKS.MD checkbox to [x].

Then push happens via post-commit hook each time.

Also note: the file hello2.md is tracked at repo root. Let me verify content "Hello World".

Also should I check whether anything references hello2.md? Let me grep.

Let me also consider: maybe there are more unchecked tasks that I should move from MISC into BOT_TASKS? No — the instruction says "Implement the unchecked tasks in BOT_TASKS.MD". Only tasks in BOT_TASKS.MD. So only "remove hello2.md".

Let me grep for hello2 references first.


It doesn't like my design at all. Fair enough.

https://openrouter.ai/logs?session_id=01a284fc-87e0-76cc-8101-bddcfb0ee167&from=2026-12-17T17:02:25.221Z&to=2026-12-17T17:17:25.221Z&model_slug=recursive/flint-v1.1-20261202:free&date_preset=past_15_minutes&transaction=gen-1797527837-PuK9J0syeEnR746iYYeU

Hmm interesting. So on main, BOT_TASKS.MD is the consolidated task list, and many tasks from MISC.md were moved there. So the design: BOT_TASKS.MD is the master task list; tasks get moved from MISC.md into BOT_TASKS.MD when done? Actually the pattern: when a task is done, it's moved into BOT_TASKS.MD as checked? Hmm.

Wait, actually maybe the design is: BOT_TASKS.MD is where the "unified" task list accumulates. The tasks in MISC.md etc. are the backlog. The workflow "Implement the unchecked tasks in BOT_TASKS.MD" — so only tasks listed in BOT_TASKS.MD are to be processed. On this branch, BOT_TASKS.md has only "- [ ] remove hello2.md".



- [ ] add any missing documentation to the rules of spider solidaire under rus/spider_solitaire.

- [ ] implement whatever else is needed for rust/spider_solitaire 

# Slack communication

```
scripts\send-slack-message "message"
```

# Github 

## Create issue
```
gh issue create --title "Issue title" --body "Describe the issue here."
```

## logs fetching by <job-id>

Template:
```
gh api /repos/russjohnson09/godot-tetris/actions/jobs/<job-id>/logs
```


- [ ] create a github issue called placeholder

- [ ] Allow a model change by commit message on .github\workflows\opencode-implement.yml

- [ ] Remove the old rust scripts related to running opencode which are no longer in use.

- [ ] Create a new github workflow that runs every hour. Picks up an issue, creates a branch and PR ticket for it.
- [ ] Shared code on the environment setup for opencode.

- [ ] Whenever a temporary script is created include this in the github artifacts with a retention of 7 days?

- [ ] Also look for any open issues that can be fixed with the current repos branch in the title

- [ ] implement rust/spider_solitaire.

- [ ] .github\workflows\opencode-implement.yml is too complex. Keep the environment setup

- [ ] increase default logging on opencode to verbose

- [ ] .github/workflows/opencode-implement.yml should include the linux build in the artifacts
- [ ] .github/workflows/opencode-implement.yml stopping from an invalid commit (not starting with "action:") should not result in the run being marked as failed


To https://github.com/russjohnson09/godot-tetris
 ! [remote rejected] HEAD -> feat/build-apk (refusing to allow a Personal Access Token to create or update workflow `.github/workflows/opencode-implement.yml` without `workflow` scope)


- [ ] .github/workflows/opencode-implement.yml "Run OpenCode implement" sometimes incorrectly commits as the author from environment variable GH_TOKEN which is the personal access token for r



- [ ] .github/workflows/opencode-implement.yml is failing on Build APK with Godot editor. See run https://github.com/russjohnson09/godot-tetris/actions/runs/49892213336/job/153758450760 for an example of this


- [ ] https://github.com/russjohnson09/godot-tetris/actions/runs/49894216982/job/153763007820

- [ ] Add a terminal only version of rust/math_quiz/README.MD




- [ ] docs/GODOT_AGENT_RULES.MD Split this file up into the actual rules that should be followed generally and the migration tasks required on the existing projects.  The actual rules should be under docs/GODOT_GUIDELINES.MD and the migration tasks should be docs/GODOT_MIGRATION_TASKS using a checklist. The AGENTS.MD file should point to docs/GODOT_GUIDELINES.MD. The agent should only read these guidelines when actually working on godot specific tasks to keep the context small when working on rust libraries that are not godot extensions



I need to establish rules for godot projects.

Favor the creation of scenes that are instantiated with exported variables.

Favor UI being handled within godot itself with the godot extension handling only core game logic. (Exceptions to this will be explictly stated)


The ui examples just don't work at all in godot. UI is not its strongest area. Screenshots and videos could help some with confirming things look okay but not much beyond that. I think I should focus on getting strong godot extensions that are easy to use and configurable.

I can handle the UI buttons etc.


- [ ] address as much of the obvious fixes based on findings in docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD as you are able
- [ ] address fixes based on findings in docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD


- [ ] godot/checkers login should start anonymous by default and allow signing in or signing up. Signing up will link the anonymous firebase user to a email/password.


- [ ] godot/checkers apk isn't updating for me. godot version may have changed?


- [ ] docs/GODOT_CHECKERS_ANDROID_BUILD_TIME.MD I don't think anything needs to come out of this for now. I think the Dockerfile makes sense as the builder because I can use it locally as well with just docker as a dependency.


starting new opencode implement action
[10:59 AM]Openrouter free model exhausted
[10:59 AM]Using google/gemini-flash-lite-latest instead
[10:59 AM]Hours until reset 8
[10:59 AM]Minutes until reset 480
[10:59 AM]OpenCode run started — model: google/gemini-flash-lite-latest tag: godot-tetris-opencode-implement




- [ ] Communicate ip address to connect to. Host a room.

| Engine idle loop (base loop, pitch-shift with speed) | [car_idle_ext_loop.wav](https://freesound.org/people/AndrewAlexander/sounds/369054/) | AndrewAlexander | CC0 |


- [ ] https://identitytoolkit.googleapis.com/v1/accounts:signUp?key=AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM firebase -> firestore chat app to get started. Then use it for chess and others.

- [ ] by default voicebank_create should place the new voicebank in the current directory ./new_voicebank


- [ ] voicebank_creator Show examples of each sound used in a sentence and the IPA symbol for this sound. https://en.wikipedia.org/wiki/International_Phonetic_Alphabet
- [ ] voicebank_creater incorporate the straycat_wrapper to allow playback of the most recent recitation in C4


- [ ] Add a script that can detect what sounds are available against a uatau voicebank (a, i, u, e, o, etc.)



- [ ] implement simple chat using firebase https://firebase.google.com/docs/emulator-suite


<!-- - [ ] straycat_wrapper. Avoid the straycat-rs.exe download dependency by building it ourselves. -->







- [ ] docs\FREE_MAPS_ROADS_COLLISION_NAVIGATION.MD https://www.openstreetmap.org/copyright. If I depend on this map data to have accurate one to one road maps I have to keep the original license. This is just for my own personal use though so I think I just reference the fact that this is where the data came from and I'm fine. This monorepo contains a lot of other work that I do perhaps want to put on the play store but it doesn't really touch this data.

- [ ] Create a script that updates the Cargo.lock files.

commit d061203f2383ebaa60508e022b97a8122f73e0cf (HEAD -> feat/speech-synth, origin/feat/speech-synth)
Author: github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>
Date:   Sun Dec 13 13:46:18 2026 +0000

    Fix golf_kids_gui Windows wgpu-hal build

 BOT_TASKS.MD                   | 2 +-
 rust/golf_kids/Cargo.lock      | 6 +++---
 rust/golf_kids/gui/src/main.rs | 4 ++--


 You shouldn't be editing the Cargo.lock directly and perhaps I shouldn't be including this at all?

 Maybe conflicts between os's doing the build producing a different Cargo.lock.


Process unchecked tasks in order from BOT_TASKS.MD. For each task, inspect only the relevant files, implement it, run the narrowest useful check, and commit that task separately with a concise message. Update the checklist only after its commit succeeds. Don’t combine unrelated tasks into one commit. Stop on a failed check or an unclear requirement; don’t mark it complete.

So It seems like I have had maybe a couple cases where git commit is not ran with the implement above. Maybe it is a little too vague and I should call out `git commit -m "<CONCISE_MESSAGE"` in the instructions?

                                                                                              







- [ ] move all godot projects under a shared folder godot
- [ ] Search for duplicate code and missing test coverage. Create a plan for addressing this under docs/CODE_HEALTH_CHECK.MD



- [ ] The rust scripts should create a sqlite table for storing a summary and then print that summary.
- [ ] Provide a mock out of opencode that returns 0 and exits. Provide a mock out of the slack api endpoint. This should allow running of opencode-implement.sh for testing.




https://duck.ai/?chatID=ff90cdc6-1915-48ee-a9e6-f285c042037b

The biggest practical savings come from reducing back-and-forth, not just asking for a short answer. Give OpenCode the complete task, relevant constraints, and what counts as done in one prompt; avoid drip-feeding requirements or asking for repeated reviews. Also disable or avoid subagents and optional MCP/tools you don’t need, since they can add work.

You can set a small steps limit on the agent to bound its model iterations. In current OpenCode v2, the limit is intended to stop tool use at the cap; older v1 releases have had cases where the limit didn’t reliably stop the loop, so check your version. A step is a model response, not necessarily one billable request, and a low limit can make the agent stop before it finishes—choose a modest cap and verify the result yourself. 
GitHub
1

For a task prompt, something like: “Make [specific change] in [scope]. Don’t use subagents or external tools. Run [one relevant check]. Stop when it passes; report any remaining issue.” Keep the check narrow and relevant: asking it to run a broad test suite, then fix failures, then rerun can trigger several more model turns. 



- [ ] I think I've gotten a little better at quickly loading in tasks to complete but as this repo gets more complex I think the requests per individual task is increasing. I'd like to have a scheduled job that evaluates for issues with how I'm calling opencode.


- [ ] I want the implement task to report on the total requests ran. Does opencode know which model was in use when openrouter/free is in use?


- [ ] Before I can do any of these optimizations though I need accurate reporting.
- [ ] I probably want to adjust the implement script to only allow for editing of specific directories in some cases to reduce request count.



- [ ] Probably a bad idea but if I ln a github action out of the .github directory will it allow editing? It probably just won't run at all.



- [ ] Error: Requests ending with a model turn are not supported.




- [ ] create a godot extension for klondike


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
