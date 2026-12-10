
- [ ] Document the rules and any variations on Klondike solitaire under docs/
- [ ] Implement a new rust project w/ ggez that can play a game of Kondike Solitaire. Try to keep the core game logic seperate from the ggez display whenever possible.
- [ ] Create a plan for better enforcing code coverage, linting, and general best practices across all projects in this repo and place this plan under docs.

- [ ] Instead of a single BOT_TASKS.MD move this to a directory.

- [ ] add a rust project that can act as a new microphone input. It should feed a constant A4 note to the mic.


- [ ] soundboard that acts as a mic input that can redirect some other mic + act as a soundboard.
- [ ] loss https://en.wikipedia.org/wiki/Loss_(Ctrl%2BAlt%2BDel) pixel art rust library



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
