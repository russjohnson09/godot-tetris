- [ ] The crt_warp_shader should impact any child elements. It should warp the entire view and not just act as a color rectangle background.
- [ ] rust\secure_password_store has an error for ndk-context not initialized but doesn't provide the necessary instructions on how to do this. This directory should include high level instructions on how to do this with godot and include examples under the examples/ directory if necessary.
- [ ] add another extension rust/tv_static_noise as a godot extension. use this as a part of the pre-existing godot_tv_static_shader
- [ ] Is there anything that can be done to decrease the compile times of the rust projects? Put findings under docs/cargo-build-time.md. Is there a global cache and does using similar dependencies between projects reduce build time.

- [ ] add the crt_warp_shader to the godot project godot_tv_static_shader.

- [ ] Maybe move the image resources into its own library?

- [x] Rewrite the readmes with the idea that the cargo run will normally be executed in the root of the repo. Remove the need to cd into the individual directories to follow the instructions.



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
