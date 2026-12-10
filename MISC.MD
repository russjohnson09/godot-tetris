

- [ ] For klondike find some free to use svgs of cards. Make sure to document where these images are pulled from in /rust/klondike/docs/ASSETS_USED.MD. Include full links.
- [ ] klondike include a simple AI that can autoplay through the game
- [ ] klondike include a debug option that sets the game one move away from completion.
- [ ] klondike add a you won animation for the cards set on the foundation
- [ ] klondike use the soundboard library to play a you win jingle.
- [ ] klondike Include a version of the deck that differentiates hearts and diamonds and spades and clubs with their own colors.
- [ ] klondike Include a random "fun fact" about solitaire on startup


- [ ] Maybe move the image resources into its own library?

- [ ] Rewrite the readmes with the idea that the cargo run will normally be executed in the root of the repo. Remove the need to cd into the individual directories to follow the instructions.

- [ ] Create a godot extension that can warp the edges of a rectangle similar to how a crt tv might.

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
