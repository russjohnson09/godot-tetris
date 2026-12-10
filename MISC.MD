

- [ ] The tv static shader feels too uniform. Create a couple different variations of static. Use bigger blockier static patterns with waves to indicate the feeling of some radio waves or television waves coming in and causing interference but not enough for a clear picture. Look through different kinds of noise https://en.wikipedia.org/wiki/Noise_(video). Document this under rust/tv_static_shader/docs.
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
