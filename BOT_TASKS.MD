- [x] Create a new file PROJECT_SUMMARY.MD leave it blank
- [x] Put a project summary in PROJECT_SUMMARY.MD
- [x] Create a new rust project under rust/ called openrouter chat. It should be able to make a simple request to the openrouter API.
- [x] rust/openrouter_chat add documentation for how to use it.
- [x] Add a terminal based text only chat.
- [x] Add the ability to load variables from a local .env file
- [x] rust/openrouter_chat add a ggez interface for the chat
- [x] rust/openrouter_chat for the ggez UI add a models dropdown
- [x] rust/openrouter_chat is failing to build. Fix any build issues.
- [x] rust/openrouter_chat review security concerns and output the results to rust/openrouter_chat/SECURITY_SUMMARY.MD
- [x] rust/openrouter_chat Configure client with timeout: `Client::builder().timeout(Duration::from_secs(30)).build()?`
- [x] rust/openrouter_chat Implement input length limits, sanitize special characters
- [x] rust/openrouter_chat Implement client-side rate limiting and respect `Retry-After` headers.
- [x] rust/openrouter_chat cargo audit and output results to CARGO_AUDIT.MD
- [x] rust/openrouter_chat update the title to just say "chat"
- [x] rust/openrouter_chat use ggegui for the chat box, chat display and dropdown for model selections
- [x] rust/openrouter_chat feels very disorganized. Come up with a plan for reorganizing this in a way that makes sense and what documentation needs to be added. Place the summary in TECH_DEBT_REVIEW.MD
- [x] rust/openrouter_chat The dropdown looks good but there is no place to input chat messages from the user. There should be an input box available and pressing enter should send the message
- [x] rust/openrouter_chat Appears unresponsive while waiting on a response from the chat. There should be some loading chat ... displayed and the window should not freeze up.
- [x] rust/openrouter_chat holding backspace should allow deleting multiple characters
- [x] rust/openrouter_chat timeout on the chat requests can be increased to 5 minutes.
- [x] rust/openrouter_chat support google's chat API using .env variable GOOGLE_GENERATIVE_AI_API_KEY. Add a provider dropdown to switch between openrouter and google.
- [x] rust/openrouter_chat create a godot extension that shares the same core logic as the ggez / ggegui version.
- [x] rust/openrouter_chat create a new godot project that makes use of the openrouter_chat godot extension.
- [x] rust/othello add a godot extension for this.
- [x] Update the existing godot_othello project to make use of the godot extension in rust/othello.
- [x] reduce duplicate code under rust/openrouter_chat
- [x] godot_openrouter_chat should be able to store API keys by provider in a secure way using windows and android specific methods
- [x] res://../rust/othello/target/debug/othello_godot.dll is not built when running cargo build in a windows environment
- [x] godot_openrouter_chat The error message on a bad request pushes the screen when it is too long. The error message should wrap to the next line in this case.
- [x] create an example github action with workflow_dispatch that can be used to build out the android version of godot_openrouter_chat place this in example_workflows
- [x] update example_workflows\build-godot-openrouter-chat-android.yml to build the apk using the godot client
- [x] update example_workflows\build-godot-openrouter-chat-android.yml to include the built apk file in the artifacts
- [x] update example_workflows\build-godot-openrouter-chat-android.yml to have the android build path match godot_openrouter_chat\OpenRouterChatGodot.gdextension
- [x] update example_workflows\build-godot-openrouter-chat-android.yml to fix godot build errors in ANDROID_BUILD_ERRORS.MD
- [x] Create a Dockerfile under build-scripts that uses ubuntu as its base. It should be able to build rust projects with cargo and build godot projects with the godot client. It should include whatever depenencies are required. Document this Dockerfile under build-scripts/README.MD

[x] init new rust project soundboard. it should be a sharable library that plays twinkle twinkle little star

[ ] add smash mouth's all star opening melody to the soundboard
