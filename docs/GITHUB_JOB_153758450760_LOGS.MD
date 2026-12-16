2026-12-16T20:07:34.1551253Z Current runner version: '2.338.2'
2026-12-16T20:07:34.1572436Z ##[group]Runner Image Provisioner
2026-12-16T20:07:34.1573020Z Hosted Compute Agent
2026-12-16T20:07:34.1573374Z Version: 20261111.635
2026-12-16T20:07:34.1573804Z Commit: b8a594ea514ff44cadb5342986c68b1eac6e22ed
2026-12-16T20:07:34.1574245Z Build Date: 2026-11-11T01:49:01Z
2026-12-16T20:07:34.1574952Z Worker ID: {951c01cf-6f85-40e7-b8ad-740452c039fb}
2026-12-16T20:07:34.1575417Z Region: canadaeast
2026-12-16T20:07:34.1575760Z Cloud: Azure
2026-12-16T20:07:34.1576120Z ##[endgroup]
2026-12-16T20:07:34.1577001Z ##[group]Operating System
2026-12-16T20:07:34.1577403Z Ubuntu
2026-12-16T20:07:34.1577801Z 26.04.1
2026-12-16T20:07:34.1578112Z LTS
2026-12-16T20:07:34.1578459Z ##[endgroup]
2026-12-16T20:07:34.1578796Z ##[group]Runner Image
2026-12-16T20:07:34.1579194Z Image: ubuntu-26.04
2026-12-16T20:07:34.1579584Z Version: 20261129.15.1
2026-12-16T20:07:34.1580388Z Included Software: https://github.com/actions/runner-images/blob/ubuntu26/20261129.15/images/ubuntu/Ubuntu2604-Readme.md
2026-12-16T20:07:34.1581348Z Image Release: https://github.com/actions/runner-images/releases/tag/ubuntu26%2F20261129.15
2026-12-16T20:07:34.1581988Z ##[endgroup]
2026-12-16T20:07:34.1582673Z ##[group]GITHUB_TOKEN Permissions
2026-12-16T20:07:34.1584238Z Contents: read
2026-12-16T20:07:34.1584603Z Metadata: read
2026-12-16T20:07:34.1585175Z ##[endgroup]
2026-12-16T20:07:34.1586902Z Secret source: Actions
2026-12-16T20:07:34.1587488Z Cache mode: write
2026-12-16T20:07:34.1588230Z Prepare workflow directory
2026-12-16T20:07:34.1875957Z Prepare all required actions
2026-12-16T20:07:34.1936154Z Getting action download info
2026-12-16T20:07:34.5655558Z Download action repository 'actions/checkout@v6' (SHA:d23441a48e516b6c34aea4fa41551a30e30af803)
2026-12-16T20:07:34.6318606Z Download action repository 'actions-rust-lang/setup-rust-toolchain@v2' (SHA:3f76200202540b8520e0c156f4476e06c333d410)
2026-12-16T20:07:34.7892396Z Download action repository 'actions/setup-java@v4' (SHA:cf277c60eb25467037889841efdb72551f06f6c3)
2026-12-16T20:07:35.2059491Z Download action repository 'android-actions/setup-android@v4' (SHA:be39fa834029ff78f1a44aa3bb0819b8fc2bd8fd)
2026-12-16T20:07:35.4659038Z Download action repository 'actions/upload-artifact@v4' (SHA:ea165f8d65b6e75b540449e92b4886f43607fa02)
2026-12-16T20:07:35.6506665Z Getting action download info
2026-12-16T20:07:35.8306292Z Download action repository 'Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0' (SHA:d1527c8f67ef9af357290475d4af4b0fab8f12e0)
2026-12-16T20:07:36.2770749Z Complete job name: Build godot/bpm APK
2026-12-16T20:07:36.3620235Z ##[group]Run actions/checkout@v6
2026-12-16T20:07:36.3621052Z with:
2026-12-16T20:07:36.3621567Z   ref: refs/heads/feat/build-apk
2026-12-16T20:07:36.3626465Z   token: ***
2026-12-16T20:07:36.3627006Z   repository: russjohnson09/godot-tetris
2026-12-16T20:07:36.3627645Z   ssh-strict: true
2026-12-16T20:07:36.3628152Z   ssh-user: git
2026-12-16T20:07:36.3628690Z   persist-credentials: true
2026-12-16T20:07:36.3629277Z   clean: true
2026-12-16T20:07:36.3629809Z   sparse-checkout-cone-mode: true
2026-12-16T20:07:36.3630408Z   fetch-depth: 1
2026-12-16T20:07:36.3630915Z   fetch-tags: false
2026-12-16T20:07:36.3631434Z   show-progress: true
2026-12-16T20:07:36.3631987Z   lfs: false
2026-12-16T20:07:36.3632477Z   submodules: false
2026-12-16T20:07:36.3633004Z   set-safe-directory: true
2026-12-16T20:07:36.3633615Z   allow-unsafe-pr-checkout: false
2026-12-16T20:07:36.3634308Z env:
2026-12-16T20:07:36.3634951Z   GODOT_VERSION: 4.8
2026-12-16T20:07:36.3635555Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:36.3636187Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:36.3636760Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:36.3637387Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:36.3638026Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:36.3638593Z   OUT_DIR: out
2026-12-16T20:07:36.3639069Z ##[endgroup]
2026-12-16T20:07:36.5631334Z Syncing repository: russjohnson09/godot-tetris
2026-12-16T20:07:36.5634537Z ##[group]Getting Git version info
2026-12-16T20:07:36.5636098Z Working directory is '/home/runner/work/godot-tetris/godot-tetris'
2026-12-16T20:07:36.5638188Z [command]/usr/bin/git version
2026-12-16T20:07:36.5639159Z git version 2.56.1
2026-12-16T20:07:36.5643109Z ##[endgroup]
2026-12-16T20:07:36.5664236Z Temporarily overriding HOME='/home/runner/work/_temp/a6d81cff-8ad7-4e41-b913-46f02a801a0a' before making global git config changes
2026-12-16T20:07:36.5667874Z Adding repository directory to the temporary git global config as a safe directory
2026-12-16T20:07:36.5670502Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/godot-tetris/godot-tetris
2026-12-16T20:07:36.5713670Z Deleting the contents of '/home/runner/work/godot-tetris/godot-tetris'
2026-12-16T20:07:36.5717913Z ##[group]Determining repository object format
2026-12-16T20:07:36.9027576Z ##[endgroup]
2026-12-16T20:07:36.9028652Z ##[group]Initializing the repository
2026-12-16T20:07:36.9029740Z [command]/usr/bin/git init /home/runner/work/godot-tetris/godot-tetris
2026-12-16T20:07:36.9120958Z hint: Using 'master' as the name for the initial branch. This default branch name
2026-12-16T20:07:36.9122049Z hint: will change to "main" in Git 3.0. To configure the initial branch name
2026-12-16T20:07:36.9122949Z hint: to use in all of your new repositories, which will suppress this warning,
2026-12-16T20:07:36.9123657Z hint: call:
2026-12-16T20:07:36.9124073Z hint:
2026-12-16T20:07:36.9124642Z hint: 	git config --global init.defaultBranch <name>
2026-12-16T20:07:36.9125435Z hint:
2026-12-16T20:07:36.9126066Z hint: Names commonly chosen instead of 'master' are 'main', 'trunk' and
2026-12-16T20:07:36.9126963Z hint: 'development'. The just-created branch can be renamed via this command:
2026-12-16T20:07:36.9127753Z hint:
2026-12-16T20:07:36.9128181Z hint: 	git branch -m <name>
2026-12-16T20:07:36.9128662Z hint:
2026-12-16T20:07:36.9129298Z hint: Disable this message with "git config set advice.defaultBranchName false"
2026-12-16T20:07:36.9132317Z Initialized empty Git repository in /home/runner/work/godot-tetris/godot-tetris/.git/
2026-12-16T20:07:36.9145741Z [command]/usr/bin/git remote add origin https://github.com/russjohnson09/godot-tetris
2026-12-16T20:07:36.9203747Z ##[endgroup]
2026-12-16T20:07:36.9205254Z ##[group]Disabling automatic garbage collection
2026-12-16T20:07:36.9208690Z [command]/usr/bin/git config --local gc.auto 0
2026-12-16T20:07:36.9249952Z ##[endgroup]
2026-12-16T20:07:36.9251300Z ##[group]Setting up auth
2026-12-16T20:07:36.9252379Z Removing SSH command configuration
2026-12-16T20:07:36.9257053Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-16T20:07:36.9299707Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-16T20:07:36.9648397Z Removing HTTP extra header
2026-12-16T20:07:36.9653613Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-16T20:07:36.9693505Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-16T20:07:36.9924998Z Removing includeIf entries pointing to credentials config files
2026-12-16T20:07:36.9930215Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-16T20:07:36.9964410Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-16T20:07:37.0198625Z [command]/usr/bin/git config --file /home/runner/work/_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config http.https://github.com/.extraheader AUTHORIZATION: basic ***
2026-12-16T20:07:37.0243126Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/godot-tetris/godot-tetris/.git.path /home/runner/work/_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:07:37.0276227Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/godot-tetris/godot-tetris/.git/worktrees/*.path /home/runner/work/_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:07:37.0311979Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git.path /github/runner_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:07:37.0343977Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git/worktrees/*.path /github/runner_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:07:37.0372474Z ##[endgroup]
2026-12-16T20:07:37.0373623Z ##[group]Fetching the repository
2026-12-16T20:07:37.0379806Z [command]/usr/bin/git -c protocol.version=2 fetch --no-tags --prune --no-recurse-submodules --depth=1 origin +refs/heads/feat/build-apk:refs/remotes/origin/feat/build-apk
2026-12-16T20:07:37.7814945Z From https://github.com/russjohnson09/godot-tetris
2026-12-16T20:07:37.7815869Z  * [new branch]      feat/build-apk -> origin/feat/build-apk
2026-12-16T20:07:37.7821208Z ##[endgroup]
2026-12-16T20:07:37.7821636Z ##[group]Determining the checkout info
2026-12-16T20:07:37.7822070Z ##[endgroup]
2026-12-16T20:07:37.7825835Z [command]/usr/bin/git sparse-checkout disable
2026-12-16T20:07:37.7875744Z [command]/usr/bin/git config --local --unset-all extensions.worktreeConfig
2026-12-16T20:07:37.7910266Z ##[group]Checking out the ref
2026-12-16T20:07:37.7913602Z [command]/usr/bin/git checkout --progress --force -B feat/build-apk refs/remotes/origin/feat/build-apk
2026-12-16T20:07:37.9243873Z Switched to a new branch 'feat/build-apk'
2026-12-16T20:07:37.9248695Z branch 'feat/build-apk' set up to track 'origin/feat/build-apk'.
2026-12-16T20:07:37.9511503Z ##[endgroup]
2026-12-16T20:07:37.9561206Z [command]/usr/bin/git log -1 --format=%H
2026-12-16T20:07:37.9590608Z 37c1784d1b955829441f703fd851d65f5996a009
2026-12-16T20:07:37.9894675Z ##[group]Run actions-rust-lang/setup-rust-toolchain@v2
2026-12-16T20:07:37.9895185Z with:
2026-12-16T20:07:37.9895345Z   build-warnings: deny
2026-12-16T20:07:37.9895504Z   cache: true
2026-12-16T20:07:37.9895658Z   cache-on-failure: true
2026-12-16T20:07:37.9895822Z   cache-bin: true
2026-12-16T20:07:37.9895977Z   cache-provider: github
2026-12-16T20:07:37.9896153Z   cache-all-crates: false
2026-12-16T20:07:37.9896327Z   cache-workspace-crates: false
2026-12-16T20:07:37.9896508Z   cache-save-if: true
2026-12-16T20:07:37.9896664Z   cache-targets: true
2026-12-16T20:07:37.9896814Z   matcher: true
2026-12-16T20:07:37.9896961Z   override: true
2026-12-16T20:07:37.9897113Z env:
2026-12-16T20:07:37.9897254Z   GODOT_VERSION: 4.8
2026-12-16T20:07:37.9897424Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:37.9897618Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:37.9897781Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:37.9897958Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:37.9898193Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:37.9898359Z   OUT_DIR: out
2026-12-16T20:07:37.9898508Z ##[endgroup]
2026-12-16T20:07:37.9965864Z ##[start-action display=Run : construct rustup command line;id=__actions-rust-lang_setup-rust-toolchain.flags]
2026-12-16T20:07:37.9997557Z ##[group]Run : construct rustup command line
2026-12-16T20:07:37.9997882Z : construct rustup command line
2026-12-16T20:07:37.9998216Z echo "targets=$(for t in ${_srt_targets//,/ }; do echo -n ' --target' $t; done)" >> $GITHUB_OUTPUT
2026-12-16T20:07:37.9998633Z echo "components=$(for c in ${_srt_components//,/ }; do echo -n ' --component' $c; done)" >> $GITHUB_OUTPUT
2026-12-16T20:07:37.9998951Z echo "downgrade=" >> $GITHUB_OUTPUT
2026-12-16T20:07:38.0030939Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:07:38.0031193Z env:
2026-12-16T20:07:38.0031348Z   GODOT_VERSION: 4.8
2026-12-16T20:07:38.0031526Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:38.0031905Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:38.0032072Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:38.0032250Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:38.0032440Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:38.0032615Z   OUT_DIR: out
2026-12-16T20:07:38.0032768Z   _srt_targets: 
2026-12-16T20:07:38.0032920Z   _srt_components: 
2026-12-16T20:07:38.0064232Z ##[endgroup]
2026-12-16T20:07:38.0168270Z ##[end-action id=__actions-rust-lang_setup-rust-toolchain.flags;outcome=success;conclusion=success;duration_ms=20]
2026-12-16T20:07:38.0173234Z ##[start-action display=Setting Environment Variables;id=__actions-rust-lang_setup-rust-toolchain.__run]
2026-12-16T20:07:38.0190027Z ##[group]Run if [[ -z ${CARGO_INCREMENTAL+set} ]]; then
2026-12-16T20:07:38.0190323Z if [[ -z ${CARGO_INCREMENTAL+set} ]]; then
2026-12-16T20:07:38.0190548Z   echo "CARGO_INCREMENTAL=0" >> $GITHUB_ENV
2026-12-16T20:07:38.0190753Z fi
2026-12-16T20:07:38.0190954Z if [[ -z ${CARGO_PROFILE_DEV_DEBUG+set} ]]; then
2026-12-16T20:07:38.0191194Z   echo "CARGO_PROFILE_DEV_DEBUG=0" >> $GITHUB_ENV
2026-12-16T20:07:38.0191398Z fi
2026-12-16T20:07:38.0191561Z if [[ -z ${CARGO_TERM_COLOR+set} ]]; then
2026-12-16T20:07:38.0191786Z   echo "CARGO_TERM_COLOR=always" >> $GITHUB_ENV
2026-12-16T20:07:38.0191994Z fi
2026-12-16T20:07:38.0192155Z if [[ -z ${RUST_BACKTRACE+set} ]]; then
2026-12-16T20:07:38.0192374Z   echo "RUST_BACKTRACE=short" >> $GITHUB_ENV
2026-12-16T20:07:38.0192566Z fi
2026-12-16T20:07:38.0192755Z if [[ -z ${RUSTFLAGS+set} && $_srt_NEW_RUSTFLAGS != "" ]]; then
2026-12-16T20:07:38.0193020Z   echo "RUSTFLAGS=$_srt_NEW_RUSTFLAGS" >> $GITHUB_ENV
2026-12-16T20:07:38.0193230Z fi
2026-12-16T20:07:38.0193446Z if [[ -z ${CARGO_BUILD_WARNINGS+set} && $_srt_CARGO_BUILD_WARNINGS != "" ]]; then
2026-12-16T20:07:38.0193923Z   echo "CARGO_BUILD_WARNINGS=$_srt_CARGO_BUILD_WARNINGS" >> $GITHUB_ENV
2026-12-16T20:07:38.0194239Z fi
2026-12-16T20:07:38.0194406Z # Enable faster sparse index on nightly
2026-12-16T20:07:38.0194646Z # The value is ignored on stable and causes no problems
2026-12-16T20:07:38.0195188Z # https://internals.rust-lang.org/t/call-for-testing-cargo-sparse-registry/16862
2026-12-16T20:07:38.0195521Z if [[ -z ${CARGO_UNSTABLE_SPARSE_REGISTRY+set} ]]; then
2026-12-16T20:07:38.0195787Z   echo "CARGO_UNSTABLE_SPARSE_REGISTRY=true" >> $GITHUB_ENV
2026-12-16T20:07:38.0196004Z fi
2026-12-16T20:07:38.0196195Z if [[ -z ${CARGO_REGISTRIES_CRATES_IO_PROTOCOL+set} ]]; then
2026-12-16T20:07:38.0196476Z   echo "CARGO_REGISTRIES_CRATES_IO_PROTOCOL=sparse" >> $GITHUB_ENV
2026-12-16T20:07:38.0196709Z fi
2026-12-16T20:07:38.0224532Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:07:38.0224874Z env:
2026-12-16T20:07:38.0225047Z   GODOT_VERSION: 4.8
2026-12-16T20:07:38.0225218Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:38.0225411Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:38.0225579Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:38.0225755Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:38.0225947Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:38.0226120Z   OUT_DIR: out
2026-12-16T20:07:38.0226267Z   _srt_NEW_RUSTFLAGS: 
2026-12-16T20:07:38.0226433Z   _srt_CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:38.0226606Z ##[endgroup]
2026-12-16T20:07:38.0281405Z ##[end-action id=__actions-rust-lang_setup-rust-toolchain.__run;outcome=success;conclusion=success;duration_ms=10]
2026-12-16T20:07:38.0283338Z ##[start-action display=Install Rust Problem Matcher;id=__actions-rust-lang_setup-rust-toolchain.__run_2]
2026-12-16T20:07:38.0307833Z ##[group]Run echo "::add-matcher::/home/runner/work/_actions/actions-rust-lang/setup-rust-toolchain/v2/rust.json"
2026-12-16T20:07:38.0308309Z echo "::add-matcher::/home/runner/work/_actions/actions-rust-lang/setup-rust-toolchain/v2/rust.json"
2026-12-16T20:07:38.0336283Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:07:38.0336512Z env:
2026-12-16T20:07:38.0336661Z   GODOT_VERSION: 4.8
2026-12-16T20:07:38.0336834Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:38.0337026Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:38.0337196Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:38.0337370Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:38.0337565Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:38.0337735Z   OUT_DIR: out
2026-12-16T20:07:38.0337887Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:38.0338052Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:38.0338221Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:38.0338387Z   RUST_BACKTRACE: short
2026-12-16T20:07:38.0338548Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:38.0338730Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:38.0338936Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:38.0339136Z ##[endgroup]
2026-12-16T20:07:38.0406453Z ##[end-action id=__actions-rust-lang_setup-rust-toolchain.__run_2;outcome=success;conclusion=success;duration_ms=12]
2026-12-16T20:07:38.0409358Z ##[start-action display=Install rustup, if needed;id=__actions-rust-lang_setup-rust-toolchain.__run_3]
2026-12-16T20:07:38.0424489Z ##[group]Run if ! command -v rustup &> /dev/null ; then
2026-12-16T20:07:38.0424890Z if ! command -v rustup &> /dev/null ; then
2026-12-16T20:07:38.0425297Z   curl --proto '=https' --tlsv1.2 --retry 10 --retry-connrefused -fsSL "https://sh.rustup.rs" | sh -s -- --default-toolchain none -y
2026-12-16T20:07:38.0425657Z 
2026-12-16T20:07:38.0425847Z   # Resolve the correct CARGO_HOME path depending on OS
2026-12-16T20:07:38.0426088Z   if [[ "$RUNNER_OS" == "Windows" ]]; then
2026-12-16T20:07:38.0426375Z     echo "${CARGO_HOME:-$USERPROFILE/.cargo}/bin" | sed 's|/|\\|g' >> $GITHUB_PATH
2026-12-16T20:07:38.0426839Z   else
2026-12-16T20:07:38.0427129Z     echo "${CARGO_HOME:-$HOME/.cargo}/bin" >> $GITHUB_PATH
2026-12-16T20:07:38.0427344Z   fi
2026-12-16T20:07:38.0427491Z fi
2026-12-16T20:07:38.0455422Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:07:38.0455644Z env:
2026-12-16T20:07:38.0455802Z   GODOT_VERSION: 4.8
2026-12-16T20:07:38.0455977Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:38.0456171Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:38.0456339Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:38.0456516Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:38.0456706Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:38.0456886Z   OUT_DIR: out
2026-12-16T20:07:38.0457041Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:38.0457208Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:38.0457382Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:38.0457549Z   RUST_BACKTRACE: short
2026-12-16T20:07:38.0457718Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:38.0457924Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:38.0458130Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:38.0458331Z   RUNNER_OS: Linux
2026-12-16T20:07:38.0458487Z ##[endgroup]
2026-12-16T20:07:38.0515274Z ##[end-action id=__actions-rust-lang_setup-rust-toolchain.__run_3;outcome=success;conclusion=success;duration_ms=10]
2026-12-16T20:07:38.0519464Z ##[start-action display=rustup toolchain install stable;id=__actions-rust-lang_setup-rust-toolchain.__run_4]
2026-12-16T20:07:38.0535870Z ##[group]Run # Check if value is set
2026-12-16T20:07:38.0536105Z # Check if value is set
2026-12-16T20:07:38.0536298Z if [[ -n "$_srt_rust_src_dir" ]]
2026-12-16T20:07:38.0536487Z then
2026-12-16T20:07:38.0536660Z   # If value is set the directory must exist
2026-12-16T20:07:38.0536876Z   if [[ -d "$_srt_rust_src_dir" ]]
2026-12-16T20:07:38.0537062Z   then
2026-12-16T20:07:38.0537225Z     cd "$_srt_rust_src_dir"
2026-12-16T20:07:38.0537529Z   else
2026-12-16T20:07:38.0537741Z     echo "'rust-src-dir' does not point to an existing directory" >&2
2026-12-16T20:07:38.0538041Z     echo "The value of 'rust-src-dir' is: ${_srt_rust_src_dir}" >&2
2026-12-16T20:07:38.0538274Z     exit 1
2026-12-16T20:07:38.0538425Z   fi
2026-12-16T20:07:38.0538568Z fi
2026-12-16T20:07:38.0538796Z if [[ -z "$_srt_toolchain" && ( -f "rust-toolchain" || -f "rust-toolchain.toml") ]]
2026-12-16T20:07:38.0539049Z then
2026-12-16T20:07:38.0539227Z   # Install the toolchain as specified in the file
2026-12-16T20:07:38.0539496Z   # rustup show is the old way that implicitly installed a toolchain
2026-12-16T20:07:38.0539765Z   # rustup toolchain install is the new explicit way
2026-12-16T20:07:38.0540069Z   # https://github.com/rust-lang/rustup/issues/3635#issuecomment-2343511297
2026-12-16T20:07:38.0540385Z   rustup show active-toolchain || rustup toolchain install
2026-12-16T20:07:38.0540627Z   if [[ -n $_srt_components ]]; then
2026-12-16T20:07:38.0540850Z     rustup component add ${_srt_components//,/ }
2026-12-16T20:07:38.0541052Z   fi
2026-12-16T20:07:38.0541214Z   if [[ -n $_srt_targets ]]; then
2026-12-16T20:07:38.0541421Z     rustup target add ${_srt_targets//,/ }
2026-12-16T20:07:38.0541621Z   fi
2026-12-16T20:07:38.0541760Z else
2026-12-16T20:07:38.0541915Z   if [[ -z "$_srt_toolchain" ]]
2026-12-16T20:07:38.0542093Z   then
2026-12-16T20:07:38.0542245Z     _srt_toolchain=stable
2026-12-16T20:07:38.0542416Z   fi
2026-12-16T20:07:38.0542657Z   rustup toolchain install ${_srt_toolchain//,/ }  --profile minimal --no-self-update
2026-12-16T20:07:38.0542941Z   # Take the last element from the list
2026-12-16T20:07:38.0543268Z   if [[ "$_srt_override" == "true" ]]
2026-12-16T20:07:38.0543459Z   then
2026-12-16T20:07:38.0543632Z     rustup override set ${_srt_toolchain//*,/ }
2026-12-16T20:07:38.0543830Z   fi
2026-12-16T20:07:38.0543972Z fi
2026-12-16T20:07:38.0570984Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:07:38.0571204Z env:
2026-12-16T20:07:38.0571352Z   GODOT_VERSION: 4.8
2026-12-16T20:07:38.0571523Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:38.0571714Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:38.0571884Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:38.0572066Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:38.0572254Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:38.0572421Z   OUT_DIR: out
2026-12-16T20:07:38.0572571Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:38.0572736Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:38.0572908Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:38.0573071Z   RUST_BACKTRACE: short
2026-12-16T20:07:38.0573263Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:38.0573445Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:38.0573651Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:38.0573846Z   _srt_toolchain: 
2026-12-16T20:07:38.0573994Z   _srt_targets: 
2026-12-16T20:07:38.0574142Z   _srt_components: 
2026-12-16T20:07:38.0574294Z   _srt_override: true
2026-12-16T20:07:38.0574453Z   _srt_rust_src_dir: 
2026-12-16T20:07:38.0574608Z ##[endgroup]
2026-12-16T20:07:38.2225958Z info: syncing channel updates for stable-x86_64-unknown-linux-gnu
2026-12-16T20:07:38.2946932Z 
2026-12-16T20:07:38.3019709Z   stable-x86_64-unknown-linux-gnu unchanged - rustc 1.100.1 (20ddd0171 2026-11-25)
2026-12-16T20:07:38.3019999Z 
2026-12-16T20:07:38.3084881Z info: override toolchain for /home/runner/work/godot-tetris/godot-tetris set to stable-x86_64-unknown-linux-gnu
2026-12-16T20:07:38.3108553Z ##[end-action id=__actions-rust-lang_setup-rust-toolchain.__run_4;outcome=success;conclusion=success;duration_ms=258]
2026-12-16T20:07:38.3111133Z ##[start-action display=Print installed versions;id=__actions-rust-lang_setup-rust-toolchain.versions]
2026-12-16T20:07:38.3131961Z ##[group]Run echo "rustc-version=$(rustc --version)" >> $GITHUB_OUTPUT
2026-12-16T20:07:38.3132295Z echo "rustc-version=$(rustc --version)" >> $GITHUB_OUTPUT
2026-12-16T20:07:38.3132554Z _srt_VERBOSE=$(rustc --version --verbose)
2026-12-16T20:07:38.3132767Z echo "$_srt_VERBOSE"
2026-12-16T20:07:38.3132986Z echo "cargo-version=$(cargo --version)" >> $GITHUB_OUTPUT
2026-12-16T20:07:38.3133218Z cargo --version --verbose
2026-12-16T20:07:38.3133445Z echo "rustup-version=$(rustup --version)" >> $GITHUB_OUTPUT
2026-12-16T20:07:38.3133677Z rustup --version
2026-12-16T20:07:38.3133843Z 
2026-12-16T20:07:38.3134118Z _srt_DATE=$(echo "$_srt_VERBOSE" | sed -ne 's/^commit-date: \(20[0-9][0-9]\)-\([01][0-9]\)-\([0-3][0-9]\)$/\1\2\3/p')
2026-12-16T20:07:38.3134479Z _srt_HASH=$(echo "$_srt_VERBOSE" | sed -ne 's/^commit-hash: //p')
2026-12-16T20:07:38.3135046Z echo "cachekey=$(echo $_srt_DATE$_srt_HASH | head -c12)" >> $GITHUB_OUTPUT
2026-12-16T20:07:38.3164150Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:07:38.3164369Z env:
2026-12-16T20:07:38.3164517Z   GODOT_VERSION: 4.8
2026-12-16T20:07:38.3164921Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:38.3165111Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:38.3165281Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:38.3165457Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:38.3165646Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:38.3165817Z   OUT_DIR: out
2026-12-16T20:07:38.3165966Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:38.3166135Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:38.3166307Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:38.3166471Z   RUST_BACKTRACE: short
2026-12-16T20:07:38.3166634Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:38.3166961Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:38.3167168Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:38.3167366Z ##[endgroup]
2026-12-16T20:07:38.3455994Z rustc 1.100.1 (20ddd0171 2026-11-25)
2026-12-16T20:07:38.3456428Z binary: rustc
2026-12-16T20:07:38.3456744Z commit-hash: 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf
2026-12-16T20:07:38.3457096Z commit-date: 2026-11-25
2026-12-16T20:07:38.3457375Z host: x86_64-unknown-linux-gnu
2026-12-16T20:07:38.3457651Z release: 1.100.1
2026-12-16T20:07:38.3457895Z LLVM version: 23.1.5
2026-12-16T20:07:38.9909428Z cargo 1.100.1 (3acc79c0c 2026-11-05)
2026-12-16T20:07:38.9909741Z release: 1.100.1
2026-12-16T20:07:38.9909955Z commit-hash: 3acc79c0c841844675bc53a605922dbfc441e750
2026-12-16T20:07:38.9910189Z commit-date: 2026-11-05
2026-12-16T20:07:38.9910370Z host: x86_64-unknown-linux-gnu
2026-12-16T20:07:38.9910560Z libgit2: 1.9.6 (sys:0.21.0 vendored)
2026-12-16T20:07:38.9910838Z libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
2026-12-16T20:07:38.9911157Z ssl: OpenSSL 3.6.3 9 Jun 2026
2026-12-16T20:07:38.9911342Z os: Ubuntu 26.4.0 (resolute) [64-bit]
2026-12-16T20:07:38.9951618Z info: This is the version for the rustup toolchain manager, not the rustc compiler.
2026-12-16T20:07:39.0037676Z info: the currently active `rustc` version is `rustc 1.100.1 (20ddd0171 2026-11-25)`
2026-12-16T20:07:39.0078342Z info: This is the version for the rustup toolchain manager, not the rustc compiler.
2026-12-16T20:07:39.0078952Z rustup 1.29.3 (edbc831ce 2026-11-02)
2026-12-16T20:07:39.0166590Z info: the currently active `rustc` version is `rustc 1.100.1 (20ddd0171 2026-11-25)`
2026-12-16T20:07:39.0272201Z ##[end-action id=__actions-rust-lang_setup-rust-toolchain.versions;outcome=success;conclusion=success;duration_ms=716]
2026-12-16T20:07:39.0275272Z ##[start-action display=Downgrade registry access protocol when needed;id=__actions-rust-lang_setup-rust-toolchain.__run_5]
2026-12-16T20:07:39.0295007Z ##[group]Run # Not all versions support setting CARGO_REGISTRIES_CRATES_IO_PROTOCOL
2026-12-16T20:07:39.0295518Z # Not all versions support setting CARGO_REGISTRIES_CRATES_IO_PROTOCOL
2026-12-16T20:07:39.0295838Z # On versions 1.66, 1.67, and 1.68.0-nightly the value "sparse" is still unstable.
2026-12-16T20:07:39.0296185Z # https://github.com/dtolnay/rust-toolchain/pull/69#discussion_r1107268108
2026-12-16T20:07:39.0296527Z # If we detect an incompatible value, set it to "git" which is always supported.
2026-12-16T20:07:39.0296947Z if [[ "rustc 1.100.1 (20ddd0171 2026-11-25)" =~ ^rustc\ (1\.6[67]\.|1\.68\.0-nightly) && "${CARGO_REGISTRIES_CRATES_IO_PROTOCOL}" == "sparse" ]]; then
2026-12-16T20:07:39.0297315Z   echo "Downgrade cargo registry protocol to git"
2026-12-16T20:07:39.0297559Z   echo "CARGO_REGISTRIES_CRATES_IO_PROTOCOL=git" >> $GITHUB_ENV
2026-12-16T20:07:39.0297766Z fi
2026-12-16T20:07:39.0325553Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:07:39.0325775Z env:
2026-12-16T20:07:39.0325901Z   GODOT_VERSION: 4.8
2026-12-16T20:07:39.0326057Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:39.0326247Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:39.0326474Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:39.0326628Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:39.0326794Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:39.0326937Z   OUT_DIR: out
2026-12-16T20:07:39.0327062Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:39.0327201Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:39.0327355Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:39.0327496Z   RUST_BACKTRACE: short
2026-12-16T20:07:39.0327637Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:39.0327791Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:39.0327965Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:39.0328138Z ##[endgroup]
2026-12-16T20:07:39.0397149Z ##[end-action id=__actions-rust-lang_setup-rust-toolchain.__run_5;outcome=success;conclusion=success;duration_ms=12]
2026-12-16T20:07:39.0399220Z ##[start-action display=Setup Rust Caching;id=__actions-rust-lang_setup-rust-toolchain.__Swatinem_rust-cache]
2026-12-16T20:07:39.0452968Z ##[group]Run Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0
2026-12-16T20:07:39.0453212Z with:
2026-12-16T20:07:39.0453350Z   cache-on-failure: true
2026-12-16T20:07:39.0453494Z   cache-bin: true
2026-12-16T20:07:39.0453630Z   cache-provider: github
2026-12-16T20:07:39.0453778Z   cache-all-crates: false
2026-12-16T20:07:39.0453929Z   cache-workspace-crates: false
2026-12-16T20:07:39.0454082Z   cache-targets: true
2026-12-16T20:07:39.0454221Z   save-if: true
2026-12-16T20:07:39.0454350Z   prefix-key: v0-rust
2026-12-16T20:07:39.0454482Z   add-job-id-key: true
2026-12-16T20:07:39.0454632Z   add-rust-environment-hash-key: true
2026-12-16T20:07:39.0455001Z   lookup-only: false
2026-12-16T20:07:39.0455192Z   cmd-format: {0}
2026-12-16T20:07:39.0455337Z env:
2026-12-16T20:07:39.0455455Z   GODOT_VERSION: 4.8
2026-12-16T20:07:39.0455621Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:39.0455785Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:39.0455922Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:39.0456071Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:39.0456231Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:39.0456378Z   OUT_DIR: out
2026-12-16T20:07:39.0456499Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:39.0456635Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:39.0456782Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:39.0456920Z   RUST_BACKTRACE: short
2026-12-16T20:07:39.0457060Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:39.0457216Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:39.0457389Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:39.0457559Z ##[endgroup]
2026-12-16T20:07:39.4279563Z Error: The process '/home/runner/.cargo/bin/cargo' failed with exit code 101
2026-12-16T20:07:39.4280472Z     at ExecState._setResult (file:///home/runner/work/_actions/Swatinem/rust-cache/d1527c8f67ef9af357290475d4af4b0fab8f12e0/dist/cleanup-e3M0pm4f.js:30258:25)
2026-12-16T20:07:39.4281495Z     at ExecState.CheckComplete (file:///home/runner/work/_actions/Swatinem/rust-cache/d1527c8f67ef9af357290475d4af4b0fab8f12e0/dist/cleanup-e3M0pm4f.js:30241:18)
2026-12-16T20:07:39.4282325Z     at ChildProcess.<anonymous> (file:///home/runner/work/_actions/Swatinem/rust-cache/d1527c8f67ef9af357290475d4af4b0fab8f12e0/dist/cleanup-e3M0pm4f.js:30137:27)
2026-12-16T20:07:39.4282794Z     at ChildProcess.emit (node:events:514:28)
2026-12-16T20:07:39.4283045Z     at maybeClose (node:internal/child_process:1172:16)
2026-12-16T20:07:39.4283312Z     at ChildProcess._handle.onexit (node:internal/child_process:335:5) {
2026-12-16T20:07:39.4283545Z   commandFailed: {
2026-12-16T20:07:39.4283761Z     command: 'cargo metadata --all-features --format-version 1 --no-deps',
2026-12-16T20:07:39.4284290Z     stderr: '\x1B[1m\x1B[91merror\x1B[0m: could not find `Cargo.toml` in `/home/runner/work/godot-tetris/godot-tetris` or any parent directory\n'
2026-12-16T20:07:39.4284649Z   }
2026-12-16T20:07:39.4284971Z }
2026-12-16T20:07:39.4320715Z ##[group]Cache Configuration
2026-12-16T20:07:39.4321031Z Cache Provider:
2026-12-16T20:07:39.4321179Z     github
2026-12-16T20:07:39.4321306Z Workspaces:
2026-12-16T20:07:39.4321471Z     /home/runner/work/godot-tetris/godot-tetris
2026-12-16T20:07:39.4321658Z Cache Paths:
2026-12-16T20:07:39.4321809Z     /home/runner/.cargo/bin
2026-12-16T20:07:39.4322017Z     /home/runner/.cargo/.crates.toml
2026-12-16T20:07:39.4322252Z     /home/runner/.cargo/.crates2.json
2026-12-16T20:07:39.4322440Z     /home/runner/.cargo/registry
2026-12-16T20:07:39.4322630Z     /home/runner/.cargo/git
2026-12-16T20:07:39.4322815Z     /home/runner/work/godot-tetris/godot-tetris/target
2026-12-16T20:07:39.4322999Z Restore Key:
2026-12-16T20:07:39.4323151Z     v0-rust-build-apks-Linux-x64-3fd8de23
2026-12-16T20:07:39.4323323Z Cache Key:
2026-12-16T20:07:39.4323484Z     v0-rust-build-apks-Linux-x64-3fd8de23-57adc6ad
2026-12-16T20:07:39.4323953Z .. Prefix:
2026-12-16T20:07:39.4324122Z   - v0-rust-build-apks-Linux-x64
2026-12-16T20:07:39.4324384Z .. Environment considered:
2026-12-16T20:07:39.4324594Z   - Rust Versions:
2026-12-16T20:07:39.4325001Z     - 1.100.1 x86_64-unknown-linux-gnu 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf
2026-12-16T20:07:39.4325257Z   - CARGO_BUILD_WARNINGS
2026-12-16T20:07:39.4325401Z   - CARGO_INCREMENTAL
2026-12-16T20:07:39.4325546Z   - CARGO_PROFILE_DEV_DEBUG
2026-12-16T20:07:39.4325721Z   - CARGO_REGISTRIES_CRATES_IO_PROTOCOL
2026-12-16T20:07:39.4325890Z   - CARGO_TERM_COLOR
2026-12-16T20:07:39.4326044Z   - CARGO_UNSTABLE_SPARSE_REGISTRY
2026-12-16T20:07:39.4326203Z   - RUST_BACKTRACE
2026-12-16T20:07:39.4326344Z .. Lockfiles considered:
2026-12-16T20:07:39.4326575Z   - /home/runner/work/godot-tetris/godot-tetris/rust/gba_rust/.cargo/config.toml
2026-12-16T20:07:39.4326904Z   - /home/runner/work/godot-tetris/godot-tetris/rust/gba_rust/rust-toolchain.toml
2026-12-16T20:07:39.4327233Z   - /home/runner/work/godot-tetris/godot-tetris/rust/microphone/rust-toolchain.toml
2026-12-16T20:07:39.4327591Z   - /home/runner/work/godot-tetris/godot-tetris/rust/openrouter_chat/rust-toolchain.toml
2026-12-16T20:07:39.4327931Z   - /home/runner/work/godot-tetris/godot-tetris/rust/othello/rust-toolchain.toml
2026-12-16T20:07:39.4328227Z   - /home/runner/work/godot-tetris/godot-tetris/rust/rust-toolchain.toml
2026-12-16T20:07:39.4328530Z   - /home/runner/work/godot-tetris/godot-tetris/rust/soundboard/rust-toolchain.toml
2026-12-16T20:07:39.4328844Z   - /home/runner/work/godot-tetris/godot-tetris/rust/tetris/rust-toolchain.toml
2026-12-16T20:07:39.4329260Z ##[endgroup]
2026-12-16T20:07:39.4329343Z 
2026-12-16T20:07:39.4329409Z ... Restoring cache ...
2026-12-16T20:07:39.5717690Z Cache hit for: v0-rust-build-apks-Linux-x64-3fd8de23-57adc6ad
2026-12-16T20:07:40.0556062Z Received 1648282 of 1648282 (100.0%), 4.6 MBs/sec
2026-12-16T20:07:40.0556492Z Cache Size: ~2 MB (1648282 B)
2026-12-16T20:07:40.0575382Z [command]/usr/bin/tar -xf /home/runner/work/_temp/af8c7761-818c-4fef-98a7-55001a941726/cache.tzst -P -C /home/runner/work/godot-tetris/godot-tetris --use-compress-program unzstd
2026-12-16T20:07:40.0707654Z Cache restored successfully
2026-12-16T20:07:40.0711332Z Restored from cache key "v0-rust-build-apks-Linux-x64-3fd8de23-57adc6ad" full match: true.
2026-12-16T20:07:40.0787852Z ##[end-action id=__actions-rust-lang_setup-rust-toolchain.__Swatinem_rust-cache;outcome=success;conclusion=success;duration_ms=1038]
2026-12-16T20:07:40.0836617Z ##[group]Run sudo apt update
2026-12-16T20:07:40.0836818Z sudo apt update
2026-12-16T20:07:40.0837017Z sudo apt install libudev-dev libasound2-dev pkg-config -y
2026-12-16T20:07:40.0864672Z shell: /usr/bin/bash -e {0}
2026-12-16T20:07:40.0864975Z env:
2026-12-16T20:07:40.0865096Z   GODOT_VERSION: 4.8
2026-12-16T20:07:40.0865235Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:40.0865402Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:40.0865546Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:40.0865712Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:40.0865874Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:40.0866016Z   OUT_DIR: out
2026-12-16T20:07:40.0866145Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:40.0866291Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:40.0866432Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:40.0866574Z   RUST_BACKTRACE: short
2026-12-16T20:07:40.0866711Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:40.0866900Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:40.0867076Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:40.0867244Z   CACHE_ON_FAILURE: true
2026-12-16T20:07:40.0867378Z ##[endgroup]
2026-12-16T20:07:40.1399310Z 
2026-12-16T20:07:40.1399914Z WARNING: apt does not have a stable CLI interface. Use with caution in scripts.
2026-12-16T20:07:40.1400126Z 
2026-12-16T20:07:40.1951189Z Get:1 file:/etc/apt/apt-mirrors.txt Mirrorlist [144 B]
2026-12-16T20:07:40.2483195Z Hit:2 http://azure.archive.ubuntu.com/ubuntu resolute InRelease
2026-12-16T20:07:40.2506806Z Get:3 http://azure.archive.ubuntu.com/ubuntu resolute-updates InRelease [137 kB]
2026-12-16T20:07:40.2537794Z Get:4 http://azure.archive.ubuntu.com/ubuntu resolute-backports InRelease [137 kB]
2026-12-16T20:07:40.2576002Z Get:5 http://azure.archive.ubuntu.com/ubuntu resolute-security InRelease [137 kB]
2026-12-16T20:07:40.2793599Z Get:6 http://azure.archive.ubuntu.com/ubuntu resolute-updates/main amd64v3 Packages [992 kB]
2026-12-16T20:07:40.2996608Z Get:14 https://packages.microsoft.com/ubuntu/26.04/prod resolute InRelease [3964 B]
2026-12-16T20:07:40.3004494Z Get:7 http://azure.archive.ubuntu.com/ubuntu resolute-updates/main Translation-en [220 kB]
2026-12-16T20:07:40.3036018Z Get:8 http://azure.archive.ubuntu.com/ubuntu resolute-updates/universe amd64v3 Packages [488 kB]
2026-12-16T20:07:40.3068221Z Get:9 http://azure.archive.ubuntu.com/ubuntu resolute-updates/universe Translation-en [164 kB]
2026-12-16T20:07:40.3081625Z Get:10 http://azure.archive.ubuntu.com/ubuntu resolute-updates/restricted amd64v3 Packages [708 kB]
2026-12-16T20:07:40.3114094Z Get:11 http://azure.archive.ubuntu.com/ubuntu resolute-updates/restricted Translation-en [145 kB]
2026-12-16T20:07:40.3126615Z Get:12 http://azure.archive.ubuntu.com/ubuntu resolute-updates/multiverse amd64v3 Packages [34.5 kB]
2026-12-16T20:07:40.3144168Z Get:13 http://azure.archive.ubuntu.com/ubuntu resolute-updates/multiverse Translation-en [6780 B]
2026-12-16T20:07:40.3156388Z Get:15 http://azure.archive.ubuntu.com/ubuntu resolute-backports/universe amd64v3 Packages [3144 B]
2026-12-16T20:07:40.3245311Z Get:16 http://azure.archive.ubuntu.com/ubuntu resolute-security/main amd64v3 Packages [862 kB]
2026-12-16T20:07:40.3587676Z Get:24 https://packages.microsoft.com/ubuntu/26.04/prod resolute/main amd64 Packages [225 kB]
2026-12-16T20:07:40.3708114Z Get:17 http://azure.archive.ubuntu.com/ubuntu resolute-security/main Translation-en [187 kB]
2026-12-16T20:07:40.3721529Z Get:18 http://azure.archive.ubuntu.com/ubuntu resolute-security/universe amd64v3 Packages [627 kB]
2026-12-16T20:07:40.3746740Z Get:19 http://azure.archive.ubuntu.com/ubuntu resolute-security/universe Translation-en [126 kB]
2026-12-16T20:07:40.3761709Z Get:20 http://azure.archive.ubuntu.com/ubuntu resolute-security/restricted amd64v3 Packages [684 kB]
2026-12-16T20:07:40.3788912Z Get:21 http://azure.archive.ubuntu.com/ubuntu resolute-security/restricted Translation-en [142 kB]
2026-12-16T20:07:40.3797318Z Get:22 http://azure.archive.ubuntu.com/ubuntu resolute-security/multiverse amd64v3 Packages [44.6 kB]
2026-12-16T20:07:40.3802978Z Get:23 http://azure.archive.ubuntu.com/ubuntu resolute-security/multiverse Translation-en [8320 B]
2026-12-16T20:07:40.3837780Z Get:25 https://packages.microsoft.com/ubuntu/26.04/prod resolute/main arm64 Packages [211 kB]
2026-12-16T20:07:40.4107855Z Get:26 https://packages.microsoft.com/ubuntu/26.04/prod resolute/main armhf Packages [1186 B]
2026-12-16T20:07:42.8469291Z Fetched 6297 kB in 0s (15.3 MB/s)
2026-12-16T20:07:43.4449596Z Reading package lists...
2026-12-16T20:07:43.6239813Z Building dependency tree...
2026-12-16T20:07:43.6245086Z Reading state information...
2026-12-16T20:07:43.6444504Z 238 packages can be upgraded. Run 'apt list --upgradable' to see them.
2026-12-16T20:07:43.6551728Z 
2026-12-16T20:07:43.6552207Z WARNING: apt does not have a stable CLI interface. Use with caution in scripts.
2026-12-16T20:07:43.6552509Z 
2026-12-16T20:07:43.6620085Z Reading package lists...
2026-12-16T20:07:43.8223456Z Building dependency tree...
2026-12-16T20:07:43.8228639Z Reading state information...
2026-12-16T20:07:43.8523294Z pkg-config is already the newest version (2.5.1-4).
2026-12-16T20:07:43.9087723Z Solving dependencies...
2026-12-16T20:07:44.0361399Z Upgrading:
2026-12-16T20:07:44.0361716Z   libasound2-data  libasound2t64
2026-12-16T20:07:44.0361909Z 
2026-12-16T20:07:44.0370472Z Installing:
2026-12-16T20:07:44.0370693Z   libasound2-dev  libudev-dev
2026-12-16T20:07:44.0370843Z 
2026-12-16T20:07:44.0378639Z Suggested packages:
2026-12-16T20:07:44.0378885Z   libasound2-doc
2026-12-16T20:07:44.0378994Z 
2026-12-16T20:07:44.0791942Z Summary:
2026-12-16T20:07:44.0792315Z   Upgrading: 2, Installing: 2, Removing: 0, Not Upgrading: 236
2026-12-16T20:07:44.1272716Z   Download size: 581 kB
2026-12-16T20:07:44.1272981Z   Space needed: 916 kB / 93.2 GB available
2026-12-16T20:07:44.1273112Z 
2026-12-16T20:07:44.1273224Z Get:1 file:/etc/apt/apt-mirrors.txt Mirrorlist [144 B]
2026-12-16T20:07:44.1908363Z Get:2 http://azure.archive.ubuntu.com/ubuntu resolute-updates/main amd64v3 libasound2t64 amd64 1.2.15.3-1ubuntu1.3 [418 kB]
2026-12-16T20:07:44.1932459Z Get:3 http://azure.archive.ubuntu.com/ubuntu resolute-updates/main amd64v3 libasound2-data all 1.2.15.3-1ubuntu1.3 [19.9 kB]
2026-12-16T20:07:44.1939878Z Get:4 http://azure.archive.ubuntu.com/ubuntu resolute-updates/main amd64v3 libasound2-dev amd64 1.2.15.3-1ubuntu1.3 [121 kB]
2026-12-16T20:07:44.1970535Z Get:5 http://azure.archive.ubuntu.com/ubuntu resolute-updates/main amd64v3 libudev-dev amd64 259.9-0ubuntu0.1 [22.0 kB]
2026-12-16T20:07:44.4546232Z Fetched 581 kB in 0s (7149 kB/s)
2026-12-16T20:07:44.4933135Z (Reading database ... 
2026-12-16T20:07:44.4933693Z (Reading database ... 5%
2026-12-16T20:07:44.4934112Z (Reading database ... 10%
2026-12-16T20:07:44.4934298Z (Reading database ... 15%
2026-12-16T20:07:44.4934448Z (Reading database ... 20%
2026-12-16T20:07:44.4934592Z (Reading database ... 25%
2026-12-16T20:07:44.4934869Z (Reading database ... 30%
2026-12-16T20:07:44.4935040Z (Reading database ... 35%
2026-12-16T20:07:44.4935184Z (Reading database ... 40%
2026-12-16T20:07:44.4935319Z (Reading database ... 45%
2026-12-16T20:07:44.4935456Z (Reading database ... 50%
2026-12-16T20:07:44.5127420Z (Reading database ... 55%
2026-12-16T20:07:44.5581750Z (Reading database ... 60%
2026-12-16T20:07:44.5800988Z (Reading database ... 65%
2026-12-16T20:07:44.6022230Z (Reading database ... 70%
2026-12-16T20:07:44.6368841Z (Reading database ... 75%
2026-12-16T20:07:44.7600927Z (Reading database ... 80%
2026-12-16T20:07:44.9606828Z (Reading database ... 85%
2026-12-16T20:07:45.1058560Z (Reading database ... 90%
2026-12-16T20:07:45.3129425Z (Reading database ... 95%
2026-12-16T20:07:45.3129788Z (Reading database ... 100%
2026-12-16T20:07:45.3130143Z (Reading database ... 214387 files and directories currently installed.)
2026-12-16T20:07:45.3170331Z Preparing to unpack .../libasound2t64_1.2.15.3-1ubuntu1.3_amd64v3.deb ...
2026-12-16T20:07:45.3213963Z Unpacking libasound2t64:amd64 (1.2.15.3-1ubuntu1.3) over (1.2.15.3-1ubuntu1.2) ...
2026-12-16T20:07:45.3685784Z Preparing to unpack .../libasound2-data_1.2.15.3-1ubuntu1.3_all.deb ...
2026-12-16T20:07:45.3704496Z Unpacking libasound2-data (1.2.15.3-1ubuntu1.3) over (1.2.15.3-1ubuntu1.2) ...
2026-12-16T20:07:45.4116509Z Selecting previously unselected package libasound2-dev:amd64.
2026-12-16T20:07:45.4226726Z Preparing to unpack .../libasound2-dev_1.2.15.3-1ubuntu1.3_amd64v3.deb ...
2026-12-16T20:07:45.4270161Z Unpacking libasound2-dev:amd64 (1.2.15.3-1ubuntu1.3) ...
2026-12-16T20:07:45.4556254Z Selecting previously unselected package libudev-dev:amd64.
2026-12-16T20:07:45.4664244Z Preparing to unpack .../libudev-dev_259.9-0ubuntu0.1_amd64v3.deb ...
2026-12-16T20:07:45.4672785Z Unpacking libudev-dev:amd64 (259.9-0ubuntu0.1) ...
2026-12-16T20:07:45.5116368Z Setting up libasound2-data (1.2.15.3-1ubuntu1.3) ...
2026-12-16T20:07:45.5136330Z Setting up libasound2t64:amd64 (1.2.15.3-1ubuntu1.3) ...
2026-12-16T20:07:45.5162962Z Setting up libudev-dev:amd64 (259.9-0ubuntu0.1) ...
2026-12-16T20:07:45.5183537Z Setting up libasound2-dev:amd64 (1.2.15.3-1ubuntu1.3) ...
2026-12-16T20:07:45.5205632Z Processing triggers for man-db (2.13.1-1build1) ...
2026-12-16T20:07:45.5229182Z Not building database; man-db/auto-update is not 'true'.
2026-12-16T20:07:45.5243080Z Processing triggers for libc-bin (2.43-2ubuntu2.7) ...
2026-12-16T20:07:46.1829656Z 
2026-12-16T20:07:46.1830368Z Running kernel seems to be up-to-date.
2026-12-16T20:07:46.1830620Z 
2026-12-16T20:07:46.1830697Z Restarting services...
2026-12-16T20:07:46.1908473Z 
2026-12-16T20:07:46.1908962Z Service restarts being deferred:
2026-12-16T20:07:46.1911354Z  systemctl restart hosted-compute-agent.service
2026-12-16T20:07:46.1911578Z 
2026-12-16T20:07:46.1912495Z No containers need to be restarted.
2026-12-16T20:07:46.1912672Z 
2026-12-16T20:07:46.1912806Z No user sessions are running outdated binaries.
2026-12-16T20:07:46.1912986Z 
2026-12-16T20:07:46.1913211Z No VM guests are running outdated hypervisor (qemu) binaries on this host.
2026-12-16T20:07:46.9945894Z ##[group]Run actions/setup-java@v4
2026-12-16T20:07:46.9946072Z with:
2026-12-16T20:07:46.9946199Z   distribution: temurin
2026-12-16T20:07:46.9946328Z   java-version: 17
2026-12-16T20:07:46.9946447Z   java-package: jdk
2026-12-16T20:07:46.9946575Z   check-latest: false
2026-12-16T20:07:46.9946698Z   server-id: github
2026-12-16T20:07:46.9946823Z   server-username: GITHUB_ACTOR
2026-12-16T20:07:46.9946971Z   server-password: GITHUB_TOKEN
2026-12-16T20:07:46.9947114Z   overwrite-settings: true
2026-12-16T20:07:46.9947257Z   job-status: success
2026-12-16T20:07:46.9948524Z   token: ***
2026-12-16T20:07:46.9948635Z env:
2026-12-16T20:07:46.9948744Z   GODOT_VERSION: 4.8
2026-12-16T20:07:46.9948881Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:46.9949038Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:46.9949168Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:46.9949314Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:46.9949468Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:46.9949634Z   OUT_DIR: out
2026-12-16T20:07:46.9949748Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:46.9949875Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:46.9950017Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:46.9950146Z   RUST_BACKTRACE: short
2026-12-16T20:07:46.9950274Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:46.9950418Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:46.9950578Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:46.9950737Z   CACHE_ON_FAILURE: true
2026-12-16T20:07:46.9951007Z ##[endgroup]
2026-12-16T20:07:47.1286765Z ##[warning]setup-java v4 is deprecated and will no longer receive updates. Please migrate to actions/setup-java@v5.
2026-12-16T20:07:47.1292119Z ##[group]Installed distributions
2026-12-16T20:07:47.1439474Z Resolved Java 17.0.21+2 from tool-cache
2026-12-16T20:07:47.1439835Z Setting Java 17.0.21+2 as the default
2026-12-16T20:07:47.1455218Z (node:2607) [DEP0040] DeprecationWarning: The `punycode` module is deprecated. Please use a userland alternative instead.
2026-12-16T20:07:47.1455851Z (Use `node --trace-deprecation ...` to show where the warning was created)
2026-12-16T20:07:47.1462617Z Creating toolchains.xml for JDK version 17 from temurin
2026-12-16T20:07:47.1636193Z Writing to /home/runner/.m2/toolchains.xml
2026-12-16T20:07:47.1638331Z 
2026-12-16T20:07:47.1638562Z Java configuration:
2026-12-16T20:07:47.1639954Z   Distribution: temurin
2026-12-16T20:07:47.1640174Z   Version: 17.0.21+2
2026-12-16T20:07:47.1641719Z   Path: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:07:47.1642120Z 
2026-12-16T20:07:47.1644059Z ##[endgroup]
2026-12-16T20:07:47.1704320Z Creating settings.xml with server-id: github
2026-12-16T20:07:47.1705333Z Writing to /home/runner/.m2/settings.xml
2026-12-16T20:07:47.1905408Z ##[group]Run set -x
2026-12-16T20:07:47.1905772Z set -x
2026-12-16T20:07:47.1906005Z set -euo pipefail
2026-12-16T20:07:47.1906290Z sudo apt-get update
2026-12-16T20:07:47.1906697Z sudo apt-get install -y --no-install-recommends xvfb
2026-12-16T20:07:47.1907487Z base_url="https://github.com/godotengine/godot/releases/download/${GODOT_VERSION}-stable"
2026-12-16T20:07:47.1908352Z full_url="${base_url}/Godot_v${GODOT_VERSION}-stable_linux.x86_64.zip"
2026-12-16T20:07:47.1908847Z 
2026-12-16T20:07:47.1909034Z echo $base_url
2026-12-16T20:07:47.1909263Z echo $full_url
2026-12-16T20:07:47.1909514Z tmp_dir="$(mktemp -d)"
2026-12-16T20:07:47.1909806Z curl -fL -o "${tmp_dir}/godot.zip" "$full_url"
2026-12-16T20:07:47.1910171Z unzip -q "${tmp_dir}/godot.zip" -d "${tmp_dir}/godot"
2026-12-16T20:07:47.1910814Z install -D -m 0755 "${tmp_dir}/godot/Godot_v${GODOT_VERSION}-stable_linux.x86_64" "$HOME/.local/bin/godot"
2026-12-16T20:07:47.1911458Z curl -fL -o "${tmp_dir}/templates.tpz" "${base_url}/Godot_v${GODOT_VERSION}-stable_export_templates.tpz"
2026-12-16T20:07:47.1912105Z templates_dir="$HOME/.local/share/godot/export_templates/${GODOT_VERSION}.stable"
2026-12-16T20:07:47.1912515Z mkdir -p "$templates_dir"
2026-12-16T20:07:47.1912980Z unzip -q "${tmp_dir}/templates.tpz" "templates/android_*.apk" "templates/version.txt" -d "${tmp_dir}/templates"
2026-12-16T20:07:47.1913711Z cp "${tmp_dir}"/templates/templates/android_*.apk "${tmp_dir}/templates/templates/version.txt" "$templates_dir/"
2026-12-16T20:07:47.1914259Z test -f "$templates_dir/android_debug.apk"
2026-12-16T20:07:47.1914596Z test -f "$templates_dir/android_release.apk"
2026-12-16T20:07:47.1915018Z "$HOME/.local/bin/godot" --version
2026-12-16T20:07:47.1915281Z 
2026-12-16T20:07:47.1915475Z # add to path
2026-12-16T20:07:47.1915719Z echo "$HOME/.local/bin" >> "$GITHUB_PATH"
2026-12-16T20:07:47.1955343Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:07:47.1955594Z env:
2026-12-16T20:07:47.1955727Z   GODOT_VERSION: 4.8
2026-12-16T20:07:47.1955869Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:47.1956036Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:47.1956180Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:47.1956338Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:47.1956496Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:47.1956640Z   OUT_DIR: out
2026-12-16T20:07:47.1956768Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:47.1956906Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:47.1957150Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:47.1957569Z   RUST_BACKTRACE: short
2026-12-16T20:07:47.1957707Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:47.1957853Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:47.1958034Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:47.1958230Z   CACHE_ON_FAILURE: true
2026-12-16T20:07:47.1958469Z   JAVA_HOME: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:07:47.1958849Z   JAVA_HOME_17_X64: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:07:47.1959206Z ##[endgroup]
2026-12-16T20:07:47.2020528Z + set -euo pipefail
2026-12-16T20:07:47.2020783Z + sudo apt-get update
2026-12-16T20:07:47.2566374Z Get:1 file:/etc/apt/apt-mirrors.txt Mirrorlist [144 B]
2026-12-16T20:07:47.2968701Z Hit:2 http://azure.archive.ubuntu.com/ubuntu resolute InRelease
2026-12-16T20:07:47.2974292Z Hit:3 http://azure.archive.ubuntu.com/ubuntu resolute-updates InRelease
2026-12-16T20:07:47.2981624Z Hit:4 http://azure.archive.ubuntu.com/ubuntu resolute-backports InRelease
2026-12-16T20:07:47.2989812Z Hit:5 http://azure.archive.ubuntu.com/ubuntu resolute-security InRelease
2026-12-16T20:07:47.5132505Z Hit:6 https://packages.microsoft.com/ubuntu/26.04/prod resolute InRelease
2026-12-16T20:07:48.1237469Z Reading package lists...
2026-12-16T20:07:48.1363190Z + sudo apt-get install -y --no-install-recommends xvfb
2026-12-16T20:07:48.1512874Z Reading package lists...
2026-12-16T20:07:48.3053225Z Building dependency tree...
2026-12-16T20:07:48.3059310Z Reading state information...
2026-12-16T20:07:48.3339939Z xvfb is already the newest version (2:21.1.22-1ubuntu1.3).
2026-12-16T20:07:48.3885432Z Solving dependencies...
2026-12-16T20:07:48.4752519Z 0 upgraded, 0 newly installed, 0 to remove and 236 not upgraded.
2026-12-16T20:07:48.4771679Z + base_url=https://github.com/godotengine/godot/releases/download/4.8-stable
2026-12-16T20:07:48.4772241Z + full_url=https://github.com/godotengine/godot/releases/download/4.8-stable/Godot_v4.8-stable_linux.x86_64.zip
2026-12-16T20:07:48.4772641Z + echo https://github.com/godotengine/godot/releases/download/4.8-stable
2026-12-16T20:07:48.4773001Z + echo https://github.com/godotengine/godot/releases/download/4.8-stable/Godot_v4.8-stable_linux.x86_64.zip
2026-12-16T20:07:48.4773357Z https://github.com/godotengine/godot/releases/download/4.8-stable
2026-12-16T20:07:48.4773767Z https://github.com/godotengine/godot/releases/download/4.8-stable/Godot_v4.8-stable_linux.x86_64.zip
2026-12-16T20:07:48.4774302Z ++ mktemp -d
2026-12-16T20:07:48.4800501Z + tmp_dir=/tmp/tmp.NC33WbWkLz
2026-12-16T20:07:48.4801048Z + curl -fL -o /tmp/tmp.NC33WbWkLz/godot.zip https://github.com/godotengine/godot/releases/download/4.8-stable/Godot_v4.8-stable_linux.x86_64.zip
2026-12-16T20:07:48.4869601Z   % Total    % Received % Xferd  Average Speed  Time    Time    Time   Current
2026-12-16T20:07:48.4870053Z                                  Dload  Upload  Total   Spent   Left   Speed
2026-12-16T20:07:48.4870327Z 
2026-12-16T20:07:48.5710024Z   0      0   0      0   0      0      0      0                              0
2026-12-16T20:07:48.5710495Z   0      0   0      0   0      0      0      0                              0
2026-12-16T20:07:48.5710843Z   0      0   0      0   0      0      0      0                              0
2026-12-16T20:07:48.5711044Z 
2026-12-16T20:07:48.8597379Z   0      0   0      0   0      0      0      0                              0
2026-12-16T20:07:48.8597809Z 100 63.88M 100 63.88M   0      0 171.2M      0                              0
2026-12-16T20:07:48.8598162Z 100 63.88M 100 63.88M   0      0 171.1M      0                              0
2026-12-16T20:07:48.8598520Z 100 63.88M 100 63.88M   0      0 171.1M      0                              0
2026-12-16T20:07:48.8627680Z + unzip -q /tmp/tmp.NC33WbWkLz/godot.zip -d /tmp/tmp.NC33WbWkLz/godot
2026-12-16T20:07:49.5901978Z + install -D -m 0755 /tmp/tmp.NC33WbWkLz/godot/Godot_v4.8-stable_linux.x86_64 /home/runner/.local/bin/godot
2026-12-16T20:07:49.6226840Z + curl -fL -o /tmp/tmp.NC33WbWkLz/templates.tpz https://github.com/godotengine/godot/releases/download/4.8-stable/Godot_v4.8-stable_export_templates.tpz
2026-12-16T20:07:49.6275053Z   % Total    % Received % Xferd  Average Speed  Time    Time    Time   Current
2026-12-16T20:07:49.6275562Z                                  Dload  Upload  Total   Spent   Left   Speed
2026-12-16T20:07:49.6275773Z 
2026-12-16T20:07:49.8658151Z   0      0   0      0   0      0      0      0                              0
2026-12-16T20:07:49.8658574Z   0      0   0      0   0      0      0      0                              0
2026-12-16T20:07:49.8658914Z   0      0   0      0   0      0      0      0                              0
2026-12-16T20:07:49.8662458Z 
2026-12-16T20:07:50.8651016Z   0      0   0      0   0      0      0      0                              0
2026-12-16T20:07:51.8641046Z  12  1.25G  12 159.8M   0      0 129.1M      0   00:09   00:01   00:08 159.8M
2026-12-16T20:07:52.8632947Z  33  1.25G  33 434.6M   0      0 194.3M      0   00:06   00:02   00:04 217.4M
2026-12-16T20:07:53.8622575Z  42  1.25G  42 548.4M   0      0 169.5M      0   00:07   00:03   00:04 182.9M
2026-12-16T20:07:54.8614972Z  58  1.25G  58 753.9M   0      0 178.0M      0   00:07   00:04   00:03 188.6M
2026-12-16T20:07:55.8609259Z  71  1.25G  71 917.9M   0      0 175.3M      0   00:07   00:05   00:02 183.7M
2026-12-16T20:07:56.8597891Z  89  1.25G  89  1.13G   0      0 185.8M      0   00:06   00:06         199.8M
2026-12-16T20:07:56.9344312Z  98  1.25G  98  1.24G   0      0 176.1M      0   00:07   00:07         167.9M
2026-12-16T20:07:56.9345160Z 100  1.25G 100  1.25G   0      0 176.3M      0   00:07   00:07         167.9M
2026-12-16T20:07:56.9345511Z 100  1.25G 100  1.25G   0      0 176.3M      0   00:07   00:07         167.9M
2026-12-16T20:07:56.9345864Z 100  1.25G 100  1.25G   0      0 176.3M      0   00:07   00:07         167.9M
2026-12-16T20:07:56.9419593Z + templates_dir=/home/runner/.local/share/godot/export_templates/4.8.stable
2026-12-16T20:07:56.9420078Z + mkdir -p /home/runner/.local/share/godot/export_templates/4.8.stable
2026-12-16T20:07:56.9453463Z + unzip -q /tmp/tmp.NC33WbWkLz/templates.tpz 'templates/android_*.apk' templates/version.txt -d /tmp/tmp.NC33WbWkLz/templates
2026-12-16T20:07:57.8774300Z + cp /tmp/tmp.NC33WbWkLz/templates/templates/android_debug.apk /tmp/tmp.NC33WbWkLz/templates/templates/android_release.apk /tmp/tmp.NC33WbWkLz/templates/templates/version.txt /home/runner/.local/share/godot/export_templates/4.8.stable/
2026-12-16T20:07:57.9322439Z + test -f /home/runner/.local/share/godot/export_templates/4.8.stable/android_debug.apk
2026-12-16T20:07:57.9323102Z + test -f /home/runner/.local/share/godot/export_templates/4.8.stable/android_release.apk
2026-12-16T20:07:57.9987351Z + /home/runner/.local/bin/godot --version
2026-12-16T20:07:57.9987740Z 4.8.stable.official.6b1d9928d
2026-12-16T20:07:58.0015242Z + echo /home/runner/.local/bin
2026-12-16T20:07:58.0567560Z ##[group]Run which godot
2026-12-16T20:07:58.0567764Z which godot
2026-12-16T20:07:58.0567918Z godot --version
2026-12-16T20:07:58.0595324Z shell: /usr/bin/bash -e {0}
2026-12-16T20:07:58.0595481Z env:
2026-12-16T20:07:58.0595600Z   GODOT_VERSION: 4.8
2026-12-16T20:07:58.0595742Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:58.0595905Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:58.0596055Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:58.0596205Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:58.0596363Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:58.0596511Z   OUT_DIR: out
2026-12-16T20:07:58.0596629Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:58.0596764Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:58.0596919Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:58.0597059Z   RUST_BACKTRACE: short
2026-12-16T20:07:58.0597194Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:58.0597344Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:58.0597565Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:58.0597736Z   CACHE_ON_FAILURE: true
2026-12-16T20:07:58.0598166Z   JAVA_HOME: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:07:58.0598448Z   JAVA_HOME_17_X64: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:07:58.0598669Z ##[endgroup]
2026-12-16T20:07:58.1097566Z /home/runner/.local/bin/godot
2026-12-16T20:07:58.1241538Z 4.8.stable.official.6b1d9928d
2026-12-16T20:07:58.2269362Z ##[group]Run set -euo pipefail
2026-12-16T20:07:58.2269663Z set -euo pipefail
2026-12-16T20:07:58.2269893Z rustup target add "${ANDROID_TARGET}"
2026-12-16T20:07:58.2270145Z cargo --version
2026-12-16T20:07:58.2299519Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:07:58.2299720Z env:
2026-12-16T20:07:58.2299844Z   GODOT_VERSION: 4.8
2026-12-16T20:07:58.2299996Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:07:58.2300162Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:07:58.2300303Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:07:58.2300463Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:07:58.2300646Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:07:58.2300787Z   OUT_DIR: out
2026-12-16T20:07:58.2300909Z   CARGO_INCREMENTAL: 0
2026-12-16T20:07:58.2301050Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:07:58.2301195Z   CARGO_TERM_COLOR: always
2026-12-16T20:07:58.2301338Z   RUST_BACKTRACE: short
2026-12-16T20:07:58.2301566Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:07:58.2301721Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:07:58.2301892Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:07:58.2302060Z   CACHE_ON_FAILURE: true
2026-12-16T20:07:58.2302261Z   JAVA_HOME: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:07:58.2302537Z   JAVA_HOME_17_X64: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:07:58.2302756Z ##[endgroup]
2026-12-16T20:07:58.4039330Z info: downloading component rust-std
2026-12-16T20:08:00.8568243Z cargo 1.100.1 (3acc79c0c 2026-11-05)
2026-12-16T20:08:00.8607408Z ##[group]Run android-actions/setup-android@v4
2026-12-16T20:08:00.8607605Z with:
2026-12-16T20:08:00.8607760Z   cmdline-tools-version: 15859902
2026-12-16T20:08:00.8607926Z   accept-android-sdk-licenses: true
2026-12-16T20:08:00.8608097Z   log-accepted-android-sdk-licenses: true
2026-12-16T20:08:00.8608272Z   packages: platform-tools
2026-12-16T20:08:00.8608408Z env:
2026-12-16T20:08:00.8608521Z   GODOT_VERSION: 4.8
2026-12-16T20:08:00.8608657Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:08:00.8608821Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:08:00.8608955Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:08:00.8609101Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:08:00.8609263Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:08:00.8609405Z   OUT_DIR: out
2026-12-16T20:08:00.8609524Z   CARGO_INCREMENTAL: 0
2026-12-16T20:08:00.8609661Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:08:00.8609802Z   CARGO_TERM_COLOR: always
2026-12-16T20:08:00.8609937Z   RUST_BACKTRACE: short
2026-12-16T20:08:00.8610091Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:08:00.8610240Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:08:00.8610410Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:08:00.8610579Z   CACHE_ON_FAILURE: true
2026-12-16T20:08:00.8610771Z   JAVA_HOME: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:08:00.8611045Z   JAVA_HOME_17_X64: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:08:00.8611263Z ##[endgroup]
2026-12-16T20:08:00.9509471Z Found preinstalled sdkmanager in /usr/local/lib/android/sdk/cmdline-tools/latest with following source.properties:
2026-12-16T20:08:00.9510013Z Pkg.Revision=20.0
2026-12-16T20:08:00.9510253Z Pkg.Path=cmdline-tools;20.0
2026-12-16T20:08:00.9510514Z Pkg.Desc=Android SDK Command-line Tools
2026-12-16T20:08:00.9510688Z 
2026-12-16T20:08:00.9510806Z Wrong version in preinstalled sdkmanager
2026-12-16T20:08:00.9511360Z Downloading commandline tools from https://dl.google.com/android/repository/commandlinetools-linux-15859902_latest.zip
2026-12-16T20:08:02.7689058Z [command]/usr/bin/unzip -o -q /home/runner/work/_temp/f279346f-d735-4810-8a2c-ef0460e5325b
2026-12-16T20:08:03.3011296Z Accepting Android SDK licenses
2026-12-16T20:08:03.3013595Z [command]/usr/local/lib/android/sdk/cmdline-tools/22.0/bin/sdkmanager --licenses
2026-12-16T20:08:05.0932498Z WARNING: The SDK Manager CLI tool (sdkmanager) is deprecated. Use Android CLI instead.
2026-12-16T20:08:05.0933413Z The 'android' binary can also be found in the cmdline-tools directory, and 'android sdk' is the replacement for 'sdkmanager'.
2026-12-16T20:08:05.0934421Z To learn more about the Android CLI and how to use it, see the documentation (https://d.android.com/tools/agents/android-cli)
2026-12-16T20:08:05.0935045Z 
2026-12-16T20:08:08.0186102Z Loading local repository...                                                     
2026-12-16T20:08:08.0186864Z [=========                              ] 25% Loading local repository...       
2026-12-16T20:08:09.3421012Z [=========                              ] 25% Fetch remote repository...        
2026-12-16T20:08:09.6228192Z [==========                             ] 26% Fetch remote repository...        
2026-12-16T20:08:09.6232578Z [============                           ] 31% Fetch remote repository...        
2026-12-16T20:08:09.6552759Z [============                           ] 32% Fetch remote repository...        
2026-12-16T20:08:09.6561193Z [=============                          ] 33% Fetch remote repository...        
2026-12-16T20:08:09.6963819Z [=============                          ] 35% Fetch remote repository...        
2026-12-16T20:08:09.6971759Z [==============                         ] 36% Fetch remote repository...        
2026-12-16T20:08:09.7118498Z [==============                         ] 37% Fetch remote repository...        
2026-12-16T20:08:09.7139118Z [===============                        ] 38% Fetch remote repository...        
2026-12-16T20:08:09.7351922Z [===============                        ] 39% Fetch remote repository...        
2026-12-16T20:08:09.7358822Z [================                       ] 40% Fetch remote repository...        
2026-12-16T20:08:09.7529433Z [================                       ] 41% Fetch remote repository...        
2026-12-16T20:08:09.7531948Z [================                       ] 42% Fetch remote repository...        
2026-12-16T20:08:09.7634841Z [=================                      ] 44% Fetch remote repository...        
2026-12-16T20:08:09.7636870Z [=================                      ] 45% Fetch remote repository...        
2026-12-16T20:08:09.7729784Z [==================                     ] 46% Fetch remote repository...        
2026-12-16T20:08:09.7731315Z [==================                     ] 47% Fetch remote repository...        
2026-12-16T20:08:09.8160811Z [===================                    ] 48% Fetch remote repository...        
2026-12-16T20:08:09.8163023Z [===================                    ] 49% Fetch remote repository...        
2026-12-16T20:08:09.8256481Z [====================                   ] 50% Fetch remote repository...        
2026-12-16T20:08:09.8258524Z [====================                   ] 51% Fetch remote repository...        
2026-12-16T20:08:09.8348143Z [====================                   ] 53% Fetch remote repository...        
2026-12-16T20:08:09.8349844Z [=====================                  ] 54% Fetch remote repository...        
2026-12-16T20:08:09.8534157Z [=====================                  ] 55% Fetch remote repository...        
2026-12-16T20:08:09.8536649Z [======================                 ] 56% Fetch remote repository...        
2026-12-16T20:08:09.8653077Z [======================                 ] 57% Fetch remote repository...        
2026-12-16T20:08:09.8655106Z [=======================                ] 58% Fetch remote repository...        
2026-12-16T20:08:09.8861471Z [=======================                ] 59% Fetch remote repository...        
2026-12-16T20:08:09.8863958Z [========================               ] 60% Fetch remote repository...        
2026-12-16T20:08:09.8916734Z [========================               ] 61% Fetch remote repository...        
2026-12-16T20:08:09.8918146Z [=========================              ] 63% Fetch remote repository...        
2026-12-16T20:08:09.8996780Z [=========================              ] 64% Fetch remote repository...        
2026-12-16T20:08:09.8999012Z [=========================              ] 65% Fetch remote repository...        
2026-12-16T20:08:09.9099517Z [==========================             ] 66% Fetch remote repository...        
2026-12-16T20:08:09.9116562Z [==========================             ] 67% Fetch remote repository...        
2026-12-16T20:08:09.9205755Z [===========================            ] 68% Fetch remote repository...        
2026-12-16T20:08:09.9235736Z [===========================            ] 69% Fetch remote repository...        
2026-12-16T20:08:09.9305819Z [============================           ] 70% Fetch remote repository...        
2026-12-16T20:08:09.9306317Z [============================           ] 72% Fetch remote repository...        
2026-12-16T20:08:10.1419111Z [=============================          ] 73% Fetch remote repository...        
2026-12-16T20:08:10.1452876Z [=============================          ] 74% Fetch remote repository...        
2026-12-16T20:08:10.1505774Z [=============================          ] 75% Fetch remote repository...        
2026-12-16T20:08:10.1589304Z [=============================          ] 75% Computing updates...              
2026-12-16T20:08:10.1595817Z [=======================================] 100% Computing updates...             
2026-12-16T20:08:10.1893017Z 7 of 8 SDK package licenses not accepted.
2026-12-16T20:08:10.1894356Z Review licenses that have not been accepted (y/N)? 
2026-12-16T20:08:10.1895003Z 1/7: License android-googletv-license:
2026-12-16T20:08:10.1895421Z ---------------------------------------
2026-12-16T20:08:10.1897657Z Terms and Conditions
2026-12-16T20:08:10.1897998Z 
2026-12-16T20:08:10.1905612Z This is the Google TV Add-on for the Android Software Development Kit License Agreement.
2026-12-16T20:08:10.1911534Z 
2026-12-16T20:08:10.1911851Z 1. Introduction
2026-12-16T20:08:10.1912120Z 
2026-12-16T20:08:10.1913544Z 1.1 The Google TV Add-on for the Android Software Development Kit (referred to in this License Agreement as the "Google TV Add-on" and specifically including the Android system files, packaged APIs, and Google APIs add-ons) is licensed to you subject to the terms of this License Agreement. This License Agreement forms a legally binding contract between you and Google in relation to your use of the Google TV Add-on.
2026-12-16T20:08:10.1928066Z 
2026-12-16T20:08:10.1928783Z 1.2 "Google" means Google Inc., a Delaware corporation with principal place of business at 1600 Amphitheatre Parkway, Mountain View, CA 94043, United States.
2026-12-16T20:08:10.1935913Z 
2026-12-16T20:08:10.1936241Z 2. Accepting this License Agreement
2026-12-16T20:08:10.1936667Z 
2026-12-16T20:08:10.1938281Z 2.1 In order to use the Google TV Add-on, you must first agree to this License Agreement. You may not use the Google TV Add-on if you do not accept this License Agreement.
2026-12-16T20:08:10.1939497Z 
2026-12-16T20:08:10.1939753Z 2.2 You can accept this License Agreement by:
2026-12-16T20:08:10.1940071Z 
2026-12-16T20:08:10.1943117Z (A) clicking to accept or agree to this License Agreement, where this option is made available to you; or
2026-12-16T20:08:10.1943778Z 
2026-12-16T20:08:10.1944404Z (B) by actually using the Google TV Add-on. In this case, you agree that use of the Google TV Add-on constitutes acceptance of the License Agreement from that point onwards.
2026-12-16T20:08:10.1945209Z 
2026-12-16T20:08:10.1946169Z 2.3 You may not use the Google TV Add-on and may not accept the Licensing Agreement if you are a person barred from receiving the Google TV Add-on under the laws of the United States or other countries including the country in which you are resident or from which you use the Google TV Add-on.
2026-12-16T20:08:10.1966748Z 
2026-12-16T20:08:10.1968207Z 2.4 If you are agreeing to be bound by this License Agreement on behalf of your employer or other entity, you represent and warrant that you have full legal authority to bind your employer or such entity to this License Agreement. If you do not have the requisite authority, you may not accept the Licensing Agreement or use the Google TV Add-on on behalf of your employer or other entity.
2026-12-16T20:08:10.1969545Z 
2026-12-16T20:08:10.1969812Z 3. Google TV Add-on License from Google
2026-12-16T20:08:10.1970110Z 
2026-12-16T20:08:10.1971031Z 3.1 Subject to the terms of this License Agreement, Google grants you a limited, worldwide, royalty-free, non- assignable and non-exclusive license to use the Google TV Add-on solely to develop applications to run on the Google TV platform.
2026-12-16T20:08:10.1972013Z 
2026-12-16T20:08:10.1973473Z 3.2 You agree that Google or third parties own all legal right, title and interest in and to the Google TV Add-on, including any Intellectual Property Rights that subsist in the Google TV Add-on. "Intellectual Property Rights" means any and all rights under patent law, copyright law, trade secret law, trademark law, and any and all other proprietary rights. Google reserves all rights not expressly granted to you.
2026-12-16T20:08:10.1976838Z 
2026-12-16T20:08:10.1979217Z 3.3 Except to the extent required by applicable third party licenses, you may not copy (except for backup purposes), modify, adapt, redistribute, decompile, reverse engineer, disassemble, or create derivative works of the Google TV Add-on or any part of the Google TV Add-on. Except to the extent required by applicable third party licenses, you may not load any part of the Google TV Add-on onto a mobile handset, television, or any other hardware device except a personal computer, combine any part of the Google TV Add-on with other software, or distribute any software or device incorporating a part of the Google TV Add-on.
2026-12-16T20:08:10.1981296Z 
2026-12-16T20:08:10.1982101Z 3.4 Use, reproduction and distribution of components of the Google TV Add-on licensed under an open source software license are governed solely by the terms of that open source software license and not this License Agreement.
2026-12-16T20:08:10.2005404Z 
2026-12-16T20:08:10.2031921Z 3.5 You agree that the form and nature of the Google TV Add-on that Google provides may change without prior notice to you and that future versions of the Google TV Add-on may be incompatible with applications developed on previous versions of the Google TV Add-on. You agree that Google may stop (permanently or temporarily) providing the Google TV Add-on (or any features within the Google TV Add-on) to you or to users generally at Google's sole discretion, without prior notice to you.
2026-12-16T20:08:10.2033699Z 
2026-12-16T20:08:10.2035650Z 3.6 Nothing in this License Agreement gives you a right to use any of Google's or it’s licensors’ trade names, trademarks, service marks, logos, domain names, or other distinctive brand features.
2026-12-16T20:08:10.2036446Z 
2026-12-16T20:08:10.2037397Z 3.7 You agree that you will not remove, obscure, or alter any proprietary rights notices (including copyright and trademark notices) that may be affixed to or contained within the Google TV Add-on.
2026-12-16T20:08:10.2038185Z 
2026-12-16T20:08:10.2038332Z 4. Use of the Google TV Add-on by You
2026-12-16T20:08:10.2038532Z 
2026-12-16T20:08:10.2039435Z 4.1 Google agrees that it obtains no right, title or interest from you (or your licensors) under this License Agreement in or to any software applications that you develop using the Google TV Add-on, including any intellectual property rights that subsist in those applications.
2026-12-16T20:08:10.2040362Z 
2026-12-16T20:08:10.2041589Z 4.2 You agree to use the Google TV Add-on and write applications only for purposes that are permitted by (a) this License Agreement and (b) any applicable law, regulation or generally accepted practices or guidelines in the relevant jurisdictions (including any laws regarding the export of data or software to and from the United States or other relevant countries).
2026-12-16T20:08:10.2048430Z 
2026-12-16T20:08:10.2050946Z 4.3 You agree that if you use the Google TV Add-on to develop applications for general public users, you will protect the privacy and legal rights of those users. If the users provide you with user names, passwords, or other login information or personal information, your must make the users aware that the information will be available to your application, and you must provide legally adequate privacy notice and protection for those users. If your application stores personal or sensitive information provided by users, it must do so securely. If the user provides your application with Google Account information, your application may only use that information to access the user's Google Account when, and for the limited purposes for which, the user has given you explicit permission to do so.
2026-12-16T20:08:10.2053402Z 
2026-12-16T20:08:10.2054843Z 4.4 You agree that you will not engage in any activity with the Google TV Add-on, including the development or distribution of an application, that interferes with, disrupts, damages, or accesses in an unauthorized manner the servers, networks, or other properties or services of any third party including, but not limited to, Google, Multichannel Video Program Distributors or any mobile communications carrier.
2026-12-16T20:08:10.2056123Z 
2026-12-16T20:08:10.2057275Z 4.5 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any data, content, or resources that you create, transmit or display through the Google TV platform and/or applications for the Google TV platform, and for the consequences of your actions (including any loss or damage which Google may suffer) by doing so.
2026-12-16T20:08:10.2058438Z 
2026-12-16T20:08:10.2059830Z 4.6 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any breach of your obligations under this License Agreement, any applicable third party contract or Terms of Service, or any applicable law or regulation, and for the consequences (including any loss or damage which Google or any third party may suffer) of any such breach.
2026-12-16T20:08:10.2061066Z 
2026-12-16T20:08:10.2061184Z 5. Your Developer Credentials
2026-12-16T20:08:10.2061352Z 
2026-12-16T20:08:10.2062260Z 5.1 You agree that you are responsible for maintaining the confidentiality of any developer credentials that may be issued to you by Google or which you may choose yourself and that you will be solely responsible for all applications that are developed under your developer credentials.
2026-12-16T20:08:10.2063171Z 
2026-12-16T20:08:10.2063284Z 6. Privacy and Information
2026-12-16T20:08:10.2063440Z 
2026-12-16T20:08:10.2066595Z 6.1 In order to continually innovate and improve the Google TV Add-on, Google may collect certain usage statistics from the software including but not limited to a unique identifier, associated IP address, version number of the software, and information on which tools and/or services in the Google TV Add-on are being used and how they are being used. Before any of this information is collected, the Google TV Add-on will notify you and seek your consent. If you withhold consent, the information will not be collected.
2026-12-16T20:08:10.2068277Z 
2026-12-16T20:08:10.2068740Z 6.2 The data collected is examined in the aggregate to improve the Google TV Add-on and is maintained in accordance with Google's Privacy Policy.
2026-12-16T20:08:10.2070160Z 
2026-12-16T20:08:10.2070380Z 7. Third Party Applications for the Google TV Platform
2026-12-16T20:08:10.2070603Z 
2026-12-16T20:08:10.2072523Z 7.1 If you use the Google TV Add-on to run applications developed by a third party or that access data, content or resources provided by a third party, you agree that Google is not responsible for those applications, data, content, or resources. You understand that all data, content or resources which you may access through such third party applications are the sole responsibility of the person from which they originated and that Google is not liable for any loss or damage that you may experience as a result of the use or access of any of those third party applications, data, content, or resources.
2026-12-16T20:08:10.2074653Z 
2026-12-16T20:08:10.2076293Z 7.2 You should be aware the data, content, and resources presented to you through such a third party application may be protected by intellectual property rights which are owned by the providers (or by other persons or companies on their behalf). You may not modify, rent, lease, loan, sell, distribute or create derivative works based on these data, content, or resources (either in whole or in part) unless you have been specifically given permission to do so by the relevant owners.
2026-12-16T20:08:10.2077782Z 
2026-12-16T20:08:10.2078622Z 7.3 You acknowledge that your use of such third party applications, data, content, or resources may be subject to separate terms between you and the relevant third party. In that case, this License Agreement does not affect your legal relationship with these third parties.
2026-12-16T20:08:10.2079477Z 
2026-12-16T20:08:10.2079580Z 8. Using Google TV APIs
2026-12-16T20:08:10.2079728Z 
2026-12-16T20:08:10.2082601Z 8.1 If you use any Google TV API to retrieve data from Google, you acknowledge that the data (“Google TV API Content”) may be protected by intellectual property rights which are owned by Google or those parties that provide the data (or by other persons or companies on their behalf). Your use of any such API may be subject to additional Terms of Service. You may not modify, rent, lease, loan, sell, distribute or create derivative works based on this data (either in whole or in part) unless allowed by the relevant Terms of Service. Some portions of the Google TV API Content are licensed to Google by third parties, including but not limited to Tribune Media Services
2026-12-16T20:08:10.2084623Z 
2026-12-16T20:08:10.2085504Z 8.2 If you use any API to retrieve a user's data from Google, you acknowledge and agree that you shall retrieve data only with the user's explicit consent and only when, and for the limited purposes for which, the user has given you permission to do so.
2026-12-16T20:08:10.2086280Z 
2026-12-16T20:08:10.2086568Z 8.3 Except as explicitly permitted in Section 3 (Google TV Add-on License from Google), you must:
2026-12-16T20:08:10.2086918Z 
2026-12-16T20:08:10.2087466Z (a) not modify nor format the Google TV API Content except to the extent reasonably and technically necessary to optimize the display such Google TV API Content in your application;
2026-12-16T20:08:10.2088060Z 
2026-12-16T20:08:10.2088676Z (b) not edit the Google TV API Content in a manner that renders the Google TV API Content inaccurate of alters its inherent meaning (provided that displaying excerpts will not violate the foregoing); or
2026-12-16T20:08:10.2089328Z 
2026-12-16T20:08:10.2089622Z (c) not create any commercial audience measurement tool or service using the Google TV API Content
2026-12-16T20:08:10.2089975Z 
2026-12-16T20:08:10.2090074Z 9. Terminating this License Agreement
2026-12-16T20:08:10.2090196Z 
2026-12-16T20:08:10.2090390Z 9.1 This License Agreement will continue to apply until terminated by either you or Google as set out below.
2026-12-16T20:08:10.2090614Z 
2026-12-16T20:08:10.2090864Z 9.2 If you want to terminate this License Agreement, you may do so by ceasing your use of the Google TV Add-on and any relevant developer credentials.
2026-12-16T20:08:10.2091145Z 
2026-12-16T20:08:10.2091268Z 9.3 Google may at any time, terminate this License Agreement with you if:
2026-12-16T20:08:10.2091430Z 
2026-12-16T20:08:10.2091540Z (A) you have breached any provision of this License Agreement; or
2026-12-16T20:08:10.2091690Z 
2026-12-16T20:08:10.2091774Z (B) Google is required to do so by law; or
2026-12-16T20:08:10.2091884Z 
2026-12-16T20:08:10.2092368Z (C) the partner with whom Google offered certain parts of Google TV Add-on (such as APIs) to you has terminated its relationship with Google or ceased to offer certain parts of the Google TV Add-on to you; or
2026-12-16T20:08:10.2092749Z 
2026-12-16T20:08:10.2093348Z (D) Google decides to no longer providing the Google TV Add-on or certain parts of the Google TV Add-on to users in the country in which you are resident or from which you use the service, or the provision of the Google TV Add-on or certain Google TV Add-on services to you by Google is, in Google's sole discretion, no longer commercially viable.
2026-12-16T20:08:10.2093941Z 
2026-12-16T20:08:10.2094894Z 9.4 When this License Agreement comes to an end, all of the legal rights, obligations and liabilities that you and Google have benefited from, been subject to (or which have accrued over time whilst this License Agreement has been in force) or which are expressed to continue indefinitely, shall be unaffected by this cessation, and the provisions of paragraph 14.7 shall continue to apply to such rights, obligations and liabilities indefinitely.
2026-12-16T20:08:10.2095721Z 
2026-12-16T20:08:10.2095793Z 10. DISCLAIMER OF WARRANTIES
2026-12-16T20:08:10.2095894Z 
2026-12-16T20:08:10.2096241Z 10.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT YOUR USE OF THE GOOGLE TV ADD-ON IS AT YOUR SOLE RISK AND THAT THE GOOGLE TV ADD-ON IS PROVIDED "AS IS" AND "AS AVAILABLE" WITHOUT WARRANTY OF ANY KIND FROM GOOGLE.
2026-12-16T20:08:10.2096612Z 
2026-12-16T20:08:10.2097117Z 10.2 YOUR USE OF THE GOOGLE TV ADD-ON AND ANY MATERIAL DOWNLOADED OR OTHERWISE OBTAINED THROUGH THE USE OF THE GOOGLE TV ADD-ON IS AT YOUR OWN DISCRETION AND RISK AND YOU ARE SOLELY RESPONSIBLE FOR ANY DAMAGE TO YOUR COMPUTER SYSTEM OR OTHER DEVICE OR LOSS OF DATA THAT RESULTS FROM SUCH USE.
2026-12-16T20:08:10.2097635Z 
2026-12-16T20:08:10.2098190Z 10.3 GOOGLE FURTHER EXPRESSLY DISCLAIMS ALL WARRANTIES AND CONDITIONS OF ANY KIND, WHETHER EXPRESS OR IMPLIED, INCLUDING, BUT NOT LIMITED TO THE IMPLIED WARRANTIES AND CONDITIONS OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NON-INFRINGEMENT.
2026-12-16T20:08:10.2098668Z 
2026-12-16T20:08:10.2098736Z 11. LIMITATION OF LIABILITY
2026-12-16T20:08:10.2098829Z 
2026-12-16T20:08:10.2099610Z 11.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT GOOGLE, ITS SUBSIDIARIES AND AFFILIATES, AND ITS LICENSORS SHALL NOT BE LIABLE TO YOU UNDER ANY THEORY OF LIABILITY FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL CONSEQUENTIAL OR EXEMPLARY DAMAGES THAT MAY BE INCURRED BY YOU, INCLUDING ANY LOSS OF DATA, WHETHER OR NOT GOOGLE OR ITS REPRESENTATIVES HAVE BEEN ADVISED OF OR SHOULD HAVE BEEN AWARE OF THE POSSIBILITY OF ANY SUCH LOSSES ARISING.
2026-12-16T20:08:10.2100386Z 
2026-12-16T20:08:10.2100445Z 12. Indemnification
2026-12-16T20:08:10.2100528Z 
2026-12-16T20:08:10.2101878Z 12.1 To the maximum extent permitted by law, you agree to defend, indemnify and hold harmless Google, its affiliates and their respective directors, officers, employees and agents from and against any and all claims, actions, suits or proceedings, as well as any and all losses, liabilities, damages, costs and expenses (including reasonable attorneys fees) arising out of or accruing from (a) your use of the Google TV Add-on, (b) any application you develop on the Google TV Add-on that infringes any copyright, trademark, trade secret, trade dress, patent or other intellectual property right of any person or defames any person or violates their rights of publicity or privacy, and (c) any non-compliance by you with this License Agreement.
2026-12-16T20:08:10.2103182Z 
2026-12-16T20:08:10.2103256Z 13. Changes to the License Agreement
2026-12-16T20:08:10.2103365Z 
2026-12-16T20:08:10.2103556Z 13.1 Google may make changes to the License Agreement as it distributes new versions of the Google TV Add-on.
2026-12-16T20:08:10.2103782Z 
2026-12-16T20:08:10.2103845Z 14. General Legal Terms
2026-12-16T20:08:10.2103937Z 
2026-12-16T20:08:10.2104527Z 14.1 This License Agreement constitute the whole legal agreement between you and Google and govern your use of the Google TV Add-on (excluding any services which Google may provide to you under a separate written agreement), and completely replace any prior agreements between you and Google in relation to the Google TV Add-on.
2026-12-16T20:08:10.2105304Z 
2026-12-16T20:08:10.2105863Z 14.2 You agree that if Google does not exercise or enforce any legal right or remedy which is contained in this License Agreement (or which Google has the benefit of under any applicable law), this will not be taken to be a formal waiver of Google's rights and that those rights or remedies will still be available to Google.
2026-12-16T20:08:10.2106427Z 
2026-12-16T20:08:10.2107039Z 14.3 If any court of law, having the jurisdiction to decide on this matter, rules that any provision of this License Agreement is invalid, then that provision will be removed from this License Agreement without affecting the rest of this License Agreement. The remaining provisions of this License Agreement will continue to be valid and enforceable.
2026-12-16T20:08:10.2107664Z 
2026-12-16T20:08:10.2108713Z 14.4 You acknowledge and agree that Google’s API data licensors and each member of the group of companies of which Google is the parent shall be third party beneficiaries to this License Agreement and that such other companies shall be entitled to directly enforce, and rely upon, any provision of this License Agreement that confers a benefit on (or rights in favor of) them. Other than this, no other person or company shall be third party beneficiaries to this License Agreement.
2026-12-16T20:08:10.2109545Z 
2026-12-16T20:08:10.2110062Z 14.5 EXPORT RESTRICTIONS. THE GOOGLE TV ADD-ON IS SUBJECT TO UNITED STATES EXPORT LAWS AND REGULATIONS. YOU MUST COMPLY WITH ALL DOMESTIC AND INTERNATIONAL EXPORT LAWS AND REGULATIONS THAT APPLY TO THE GOOGLE TV ADD-ON. THESE LAWS INCLUDE RESTRICTIONS ON DESTINATIONS, END USERS AND END USE.
2026-12-16T20:08:10.2110587Z 
2026-12-16T20:08:10.2111279Z 14.6 The rights granted in this License Agreement may not be assigned or transferred by either you or Google without the prior written approval of the other party. Neither you nor Google shall be permitted to delegate their responsibilities or obligations under this License Agreement without the prior written approval of the other party.
2026-12-16T20:08:10.2111909Z 
2026-12-16T20:08:10.2112906Z 14.7 This License Agreement, and your relationship with Google under this License Agreement, shall be governed by the laws of the State of California without regard to its conflict of laws provisions. You and Google agree to submit to the exclusive jurisdiction of the courts located within the county of Santa Clara, California to resolve any legal matter arising from this License Agreement. Notwithstanding this, you agree that Google shall still be allowed to apply for injunctive remedies (or an equivalent type of urgent legal relief) in any jurisdiction.
2026-12-16T20:08:10.2113881Z 
2026-12-16T20:08:10.2113886Z 
2026-12-16T20:08:10.2113945Z August 15, 2011
2026-12-16T20:08:10.2114093Z ---------------------------------------
2026-12-16T20:08:10.2114264Z Accept? (y/N): 
2026-12-16T20:08:10.2114426Z 2/7: License android-googlexr-license:
2026-12-16T20:08:10.2114602Z ---------------------------------------
2026-12-16T20:08:10.2115225Z To get started with the Android XR Emulator System Image SDK, you must agree to the following terms and conditions. As described below, please note that this is a preview, emulated version of the Android XR OS, subject to change, that you use at your own risk.
2026-12-16T20:08:10.2115690Z 
2026-12-16T20:08:10.2115809Z This is the Android XR Emulator System Image SDK License Agreement
2026-12-16T20:08:10.2115958Z 
2026-12-16T20:08:10.2116014Z 1. Introduction
2026-12-16T20:08:10.2116088Z 
2026-12-16T20:08:10.2116880Z 1.1 The Android Android XR Emulator System Image SDK (referred to in the License Agreement as the "SDK" and specifically including the Android system files,, packaged APIs, library files (if and when they are made available), and Google applications and APIs add-ons) is licensed to you subject to the terms of the License Agreement. The License Agreement forms a legally binding contract between you and Google in relation to your use of the SDK.
2026-12-16T20:08:10.2117742Z 
2026-12-16T20:08:10.2118140Z 1.2 "Android" means the Android software stack for devices, as made available under the Android Open Source Project, which is located at the following URL: https://source.android.com/, as updated from time to time.
2026-12-16T20:08:10.2118539Z 
2026-12-16T20:08:10.2118917Z 1.3 "Google" means Google LLC, organized under the laws of the State of Delaware, USA, and operating under the laws of the USA with principal place of business at 1600 Amphitheatre Parkway, Mountain View, CA 94043, USA.
2026-12-16T20:08:10.2119312Z 
2026-12-16T20:08:10.2119382Z 2. Accepting this License Agreement
2026-12-16T20:08:10.2119491Z 
2026-12-16T20:08:10.2119737Z 2.1 In order to use the SDK, you must first agree to the License Agreement. You may not use the SDK if you do not accept the License Agreement.
2026-12-16T20:08:10.2120003Z 
2026-12-16T20:08:10.2120179Z 2.2 By clicking to accept and/or using this SDK, you hereby agree to the terms of the License Agreement.
2026-12-16T20:08:10.2120386Z 
2026-12-16T20:08:10.2120818Z 2.3 You may not use the SDK and may not accept the License Agreement if you are a person barred from receiving the SDK under the laws of the United States or other countries, including the country in which you are resident or from which you use the SDK.
2026-12-16T20:08:10.2121271Z 
2026-12-16T20:08:10.2121909Z 2.4 If you are agreeing to be bound by the License Agreement on behalf of your employer or other entity, you represent and warrant that you have full legal authority to bind your employer or such entity to the License Agreement. If you do not have the requisite authority, you may not accept the License Agreement or use the SDK on behalf of your employer or other entity.
2026-12-16T20:08:10.2122632Z 
2026-12-16T20:08:10.2122704Z 3. SDK License from Google
2026-12-16T20:08:10.2122794Z 
2026-12-16T20:08:10.2123212Z 3.1 Subject to the terms of the License Agreement, Google grants you a limited, worldwide, royalty-free, non-assignable, non-exclusive, and non-sublicensable license to use the SDK solely to develop applications for Android XR.
2026-12-16T20:08:10.2123641Z 
2026-12-16T20:08:10.2124021Z 3.2 You may not use this SDK to develop applications for other platforms or to develop another SDK. You are of course free to develop applications for other platforms provided that this SDK is not used for that purpose.
2026-12-16T20:08:10.2124425Z 
2026-12-16T20:08:10.2125195Z 3.3 You agree that Google or third parties own all legal right, title and interest in and to the SDK, including any Intellectual Property Rights that subsist in the SDK. "Intellectual Property Rights" means any and all rights under patent law, copyright law, trade secret law, trademark law, and any and all other proprietary rights. Google reserves all rights not expressly granted to you.
2026-12-16T20:08:10.2125887Z 
2026-12-16T20:08:10.2126902Z 3.4 You may not use the SDK for any purpose not expressly permitted by the License Agreement. Except to the extent required by applicable third party licenses, you may not (a) copy (except for backup purposes), modify, adapt, redistribute, decompile, reverse engineer, disassemble, or create derivative works of the SDK or any part of the SDK; or (b) load any part of the SDK onto a mobile handset or any other hardware device except a personal computer, combine any part of the SDK with other software, or distribute any software or device incorporating a part of the SDK.
2026-12-16T20:08:10.2127879Z 
2026-12-16T20:08:10.2128611Z 3.5 Use, reproduction and distribution of components of the SDK licensed under an open source software license are governed solely by the terms of that open source software license and not the License Agreement. You agree to remain a licensee in good standing in regard to such open source software licenses under all the rights granted and to refrain from any actions that may terminate, suspend, or breach such rights.
2026-12-16T20:08:10.2129425Z 
2026-12-16T20:08:10.2130163Z 3.6 You agree that the form and nature of the SDK that Google provides may change without prior notice to you and that future versions of the SDK may be incompatible with applications developed on previous versions of the SDK. You agree that Google may stop (permanently or temporarily) providing the SDK (or any features within the SDK) to you or to users generally at Google's sole discretion, without prior notice to you.
2026-12-16T20:08:10.2130901Z 
2026-12-16T20:08:10.2131231Z 3.7 Nothing in the License Agreement gives you a right to use any of Google's trade names, trademarks, service marks, logos, domain names, or other distinctive brand features.
2026-12-16T20:08:10.2131558Z 
2026-12-16T20:08:10.2131889Z 3.8 You agree that you will not remove, obscure, or alter any proprietary rights notices (including copyright and trademark notices) that may be affixed to or contained within the SDK.
2026-12-16T20:08:10.2132247Z 
2026-12-16T20:08:10.2132312Z 4. Use of the SDK by You
2026-12-16T20:08:10.2132400Z 
2026-12-16T20:08:10.2132868Z 4.1 Google agrees that it obtains no right, title or interest from you (or your licensors) under the License Agreement in or to any software applications that you develop using the SDK, including any intellectual property rights that subsist in those applications.
2026-12-16T20:08:10.2133352Z 
2026-12-16T20:08:10.2133984Z 4.2 You agree to use the SDK and write applications only for purposes that are permitted by (a) the License Agreement and (b) any applicable law, regulation or generally accepted practices or guidelines in the relevant jurisdictions (including any laws regarding the export of data or software to and from the United States or other relevant countries).
2026-12-16T20:08:10.2134619Z 
2026-12-16T20:08:10.2136429Z 4.3 You agree that if you use the SDK to develop applications for general public users, you will protect the privacy and legal rights of those users. If the users provide you with user names, passwords, or other login information or personal information, you must make the users aware that the information will be available to your application, and you must provide legally adequate privacy notice and protection for those users. If your application stores personal or sensitive information provided by users, it must do so securely. If the user provides your application with Google Account information, your application may only use that information to access the user's Google Account when, and for the limited purposes for which, the user has given you permission to do so.
2026-12-16T20:08:10.2137773Z 
2026-12-16T20:08:10.2138414Z 4.4 You agree that you will not engage in any activity with the SDK, including the development or distribution of an application, that interferes with, disrupts, damages, or accesses in an unauthorized manner the servers, networks, or other properties or services of any third party including, but not limited to, Google or any mobile communications carrier.
2026-12-16T20:08:10.2139049Z 
2026-12-16T20:08:10.2139659Z 4.5 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any data, content, or resources that you create, transmit or display through Android and/or applications for Android, and for the consequences of your actions (including any loss or damage which Google may suffer) by doing so.
2026-12-16T20:08:10.2140271Z 
2026-12-16T20:08:10.2140955Z 4.6 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any breach of your obligations under the License Agreement, any applicable third party contract or Terms of Service, or any applicable law or regulation, and for the consequences (including any loss or damage which Google or any third party may suffer) of any such breach.
2026-12-16T20:08:10.2141642Z 
2026-12-16T20:08:10.2142166Z 4.7 The SDK is in development, and your testing and feedback are an important part of the development process. By using the SDK, you acknowledge that implementation of some features are still under development and that you should not rely on the SDK having the full functionality of a stable release.
2026-12-16T20:08:10.2142784Z 
2026-12-16T20:08:10.2142853Z 5. Your Developer Credentials
2026-12-16T20:08:10.2142956Z 
2026-12-16T20:08:10.2143461Z 5.1 You agree that you are responsible for maintaining the confidentiality of any developer credentials that may be issued to you by Google or which you may choose yourself and that you will be solely responsible for all applications that are developed under your developer credentials.
2026-12-16T20:08:10.2143978Z 
2026-12-16T20:08:10.2144040Z 6. Privacy and Information
2026-12-16T20:08:10.2144135Z 
2026-12-16T20:08:10.2145062Z 6.1 In order to continually innovate and improve the SDK, Google may collect certain usage statistics from the software including but not limited to a unique identifier, associated IP address, version number of the software, and information on which tools and/or services in the SDK are being used and how they are being used. Before any of this information is collected, the SDK will notify you and seek your consent. If you withhold consent, the information will not be collected.
2026-12-16T20:08:10.2145915Z 
2026-12-16T20:08:10.2146287Z 6.2 The data collected is examined in the aggregate to improve the SDK and is maintained in accordance with Google's Privacy Policy, which is located at the following URL: https://policies.google.com/privacy
2026-12-16T20:08:10.2146684Z 
2026-12-16T20:08:10.2146859Z 6.3 Anonymized and aggregated sets of the data may be shared with Google partners to improve the SDK.
2026-12-16T20:08:10.2147068Z 
2026-12-16T20:08:10.2147131Z 7. Third Party Applications
2026-12-16T20:08:10.2147228Z 
2026-12-16T20:08:10.2148359Z 7.1 If you use the SDK to run applications developed by a third party or that access data, content or resources provided by a third party, you agree that Google is not responsible for those applications, data, content, or resources. You understand that all data, content or resources which you may access through such third party applications are the sole responsibility of the person from which they originated and that Google is not liable for any loss or damage that you may experience as a result of the use or access of any of those third party applications, data, content, or resources.
2026-12-16T20:08:10.2149376Z 
2026-12-16T20:08:10.2150244Z 7.2 You should be aware that the data, content, and resources presented to you through such a third party application may be protected by intellectual property rights which are owned by the providers (or by other persons or companies on their behalf). You may not modify, rent, lease, loan, sell, distribute or create derivative works based on these data, content, or resources (either in whole or in part) unless you have been specifically given permission to do so by the relevant owners.
2026-12-16T20:08:10.2151088Z 
2026-12-16T20:08:10.2151578Z 7.3 You acknowledge that your use of such third party applications, data, content, or resources may be subject to separate terms between you and the relevant third party. In that case, the License Agreement does not affect your legal relationship with these third parties.
2026-12-16T20:08:10.2152071Z 
2026-12-16T20:08:10.2152136Z 8. Using Android APIs
2026-12-16T20:08:10.2152219Z 
2026-12-16T20:08:10.2152279Z 8.1 Google Data APIs
2026-12-16T20:08:10.2152364Z 
2026-12-16T20:08:10.2153236Z 8.1.1 If you use any API to retrieve data from Google, you acknowledge that the data may be protected by intellectual property rights which are owned by Google or those parties that provide the data (or by other persons or companies on their behalf). Your use of any such API may be subject to additional Terms of Service. You may not modify, rent, lease, loan, sell, distribute or create derivative works based on this data (either in whole or in part) unless allowed by the relevant Terms of Service.
2026-12-16T20:08:10.2154424Z 
2026-12-16T20:08:10.2156434Z 8.1.2 If you use any API to retrieve a user's data from Google, you acknowledge and agree that you shall retrieve data only with the user's explicit consent and only when, and for the limited purposes for which, the user has given you permission to do so. If you use the Android Recognition Service API, documented at the following URL: https://developer.android.com/reference/android/speech/RecognitionService, as updated from time to time, you acknowledge that the use of the API is subject to the Data Processing Addendum for Products where Google is a Data Processor, which is located at the following URL: https://privacy.google.com/businesses/gdprprocessorterms/, as updated from time to time. By clicking to accept, you hereby agree to the terms of the Data Processing Addendum for Products where Google is a Data Processor.
2026-12-16T20:08:10.2158000Z 
2026-12-16T20:08:10.2158085Z 9. Terminating this License Agreement
2026-12-16T20:08:10.2158202Z 
2026-12-16T20:08:10.2158388Z 9.1 The License Agreement will continue to apply until terminated by either you or Google as set out below.
2026-12-16T20:08:10.2158614Z 
2026-12-16T20:08:10.2158839Z 9.2 If you want to terminate the License Agreement, you may do so by ceasing your use of the SDK and any relevant developer credentials.
2026-12-16T20:08:10.2159095Z 
2026-12-16T20:08:10.2160309Z 9.3 Google may at any time, terminate the License Agreement with you if: (A) you have breached any provision of the License Agreement; or (B) Google is required to do so by law; or (C) the partner with whom Google offered certain parts of SDK (such as APIs) to you has terminated its relationship with Google or ceased to offer certain parts of the SDK to you; or (D) Google decides to no longer provide the SDK or certain parts of the SDK to users in the country in which you are resident or from which you use the service, or the provision of the SDK or certain SDK services to you by Google is, in Google's sole discretion, no longer commercially viable.
2026-12-16T20:08:10.2161418Z 
2026-12-16T20:08:10.2162215Z 9.4 When the License Agreement comes to an end, all of the legal rights, obligations and liabilities that you and Google have benefited from, been subject to (or which have accrued over time whilst the License Agreement has been in force) or which are expressed to continue indefinitely, shall be unaffected by this cessation, and the provisions of paragraph 14.7 shall continue to apply to such rights, obligations and liabilities indefinitely.
2026-12-16T20:08:10.2162992Z 
2026-12-16T20:08:10.2163063Z 10. DISCLAIMER OF WARRANTIES
2026-12-16T20:08:10.2163163Z 
2026-12-16T20:08:10.2163470Z 10.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT YOUR USE OF THE SDK IS AT YOUR SOLE RISK AND THAT THE SDK IS PROVIDED "AS IS" AND "AS AVAILABLE" WITHOUT WARRANTY OF ANY KIND FROM GOOGLE.
2026-12-16T20:08:10.2163808Z 
2026-12-16T20:08:10.2164279Z 10.2 YOUR USE OF THE SDK AND ANY MATERIAL DOWNLOADED OR OTHERWISE OBTAINED THROUGH THE USE OF THE SDK IS AT YOUR OWN DISCRETION AND RISK AND YOU ARE SOLELY RESPONSIBLE FOR ANY DAMAGE TO YOUR COMPUTER SYSTEM OR OTHER DEVICE OR LOSS OF DATA THAT RESULTS FROM SUCH USE.
2026-12-16T20:08:10.2164910Z 
2026-12-16T20:08:10.2165360Z 10.3 GOOGLE FURTHER EXPRESSLY DISCLAIMS ALL WARRANTIES AND CONDITIONS OF ANY KIND, WHETHER EXPRESS OR IMPLIED, INCLUDING, BUT NOT LIMITED TO THE IMPLIED WARRANTIES AND CONDITIONS OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NON-INFRINGEMENT.
2026-12-16T20:08:10.2165834Z 
2026-12-16T20:08:10.2165900Z 11. LIMITATION OF LIABILITY
2026-12-16T20:08:10.2165993Z 
2026-12-16T20:08:10.2166771Z 11.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT GOOGLE, ITS SUBSIDIARIES AND AFFILIATES, AND ITS LICENSORS SHALL NOT BE LIABLE TO YOU UNDER ANY THEORY OF LIABILITY FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, CONSEQUENTIAL OR EXEMPLARY DAMAGES THAT MAY BE INCURRED BY YOU, INCLUDING ANY LOSS OF DATA, WHETHER OR NOT GOOGLE OR ITS REPRESENTATIVES HAVE BEEN ADVISED OF OR SHOULD HAVE BEEN AWARE OF THE POSSIBILITY OF ANY SUCH LOSSES ARISING.
2026-12-16T20:08:10.2167632Z 
2026-12-16T20:08:10.2167691Z 12. Indemnification
2026-12-16T20:08:10.2167769Z 
2026-12-16T20:08:10.2169067Z 12.1 To the maximum extent permitted by law, you agree to defend, indemnify and hold harmless Google, its affiliates and their respective directors, officers, employees and agents from and against any and all claims, actions, suits or proceedings, as well as any and all losses, liabilities, damages, costs and expenses (including reasonable attorneys fees) arising out of or accruing from (a) your use of the SDK, (b) any application you develop on the SDK that infringes any copyright, trademark, trade secret, trade dress, patent or other intellectual property right of any person or defames any person or violates their rights of publicity or privacy, and (c) any non-compliance by you with the License Agreement.
2026-12-16T20:08:10.2170308Z 
2026-12-16T20:08:10.2170382Z 13. Changes to the License Agreement
2026-12-16T20:08:10.2170492Z 
2026-12-16T20:08:10.2170905Z 13.1 Google may make changes to the License Agreement as it distributes new versions of the SDK. When these changes are made, Google will make a new version of the License Agreement available on the website where the SDK is made available.
2026-12-16T20:08:10.2171338Z 
2026-12-16T20:08:10.2171400Z 14. General Legal Terms
2026-12-16T20:08:10.2171489Z 
2026-12-16T20:08:10.2172033Z 14.1 The License Agreement constitutes the whole legal agreement between you and Google and governs your use of the SDK (excluding any services which Google may provide to you under a separate written agreement), and completely replaces any prior agreements between you and Google in relation to the SDK.
2026-12-16T20:08:10.2172591Z 
2026-12-16T20:08:10.2173239Z 14.2 You agree that if Google does not exercise or enforce any legal right or remedy which is contained in the License Agreement (or which Google has the benefit of under any applicable law), this will not be taken to be a formal waiver of Google's rights and that those rights or remedies will still be available to Google.
2026-12-16T20:08:10.2173805Z 
2026-12-16T20:08:10.2174410Z 14.3 If any court of law, having the jurisdiction to decide on this matter, rules that any provision of the License Agreement is invalid, then that provision will be removed from the License Agreement without affecting the rest of the License Agreement. The remaining provisions of the License Agreement will continue to be valid and enforceable.
2026-12-16T20:08:10.2175116Z 
2026-12-16T20:08:10.2175900Z 14.4 You acknowledge and agree that each member of the group of companies of which Google is the parent shall be third party beneficiaries to the License Agreement and that such other companies shall be entitled to directly enforce, and rely upon, any provision of the License Agreement that confers a benefit on (or rights in favor of) them. Other than this, no other person or company shall be third party beneficiaries to the License Agreement.
2026-12-16T20:08:10.2176677Z 
2026-12-16T20:08:10.2177148Z 14.5 EXPORT RESTRICTIONS. THE SDK IS SUBJECT TO UNITED STATES EXPORT LAWS AND REGULATIONS. YOU MUST COMPLY WITH ALL DOMESTIC AND INTERNATIONAL EXPORT LAWS AND REGULATIONS THAT APPLY TO THE SDK. THESE LAWS INCLUDE RESTRICTIONS ON DESTINATIONS, END USERS AND END USE.
2026-12-16T20:08:10.2177627Z 
2026-12-16T20:08:10.2178227Z 14.6 The rights granted in the License Agreement may not be assigned or transferred by either you or Google without the prior written approval of the other party. Neither you nor Google shall be permitted to delegate their responsibilities or obligations under the License Agreement without the prior written approval of the other party.
2026-12-16T20:08:10.2178833Z 
2026-12-16T20:08:10.2179822Z 14.7 The License Agreement, and your relationship with Google under the License Agreement, shall be governed by the laws of the State of California without regard to its conflict of laws provisions. You and Google agree to submit to the exclusive jurisdiction of the courts located within the county of Santa Clara, California to resolve any legal matter arising from the License Agreement. Notwithstanding this, you agree that Google shall still be allowed to apply for injunctive remedies (or an equivalent type of urgent legal relief) in any jurisdiction.
2026-12-16T20:08:10.2180960Z ---------------------------------------
2026-12-16T20:08:10.2181123Z Accept? (y/N): 
2026-12-16T20:08:10.2181279Z 3/7: License android-sdk-arm-dbt-license:
2026-12-16T20:08:10.2181459Z ---------------------------------------
2026-12-16T20:08:10.2181621Z Terms and Conditions
2026-12-16T20:08:10.2181701Z 
2026-12-16T20:08:10.2181814Z This is the Android Software Development Kit License Agreement
2026-12-16T20:08:10.2181966Z 
2026-12-16T20:08:10.2182022Z 1. Introduction
2026-12-16T20:08:10.2182094Z 
2026-12-16T20:08:10.2182743Z 1.1 The Android Software Development Kit (referred to in the License Agreement as the "SDK" and specifically including the Android system files, packaged APIs, and Google APIs add-ons) is licensed to you subject to the terms of the License Agreement. The License Agreement forms a legally binding contract between you and Google in relation to your use of the SDK.
2026-12-16T20:08:10.2183387Z 
2026-12-16T20:08:10.2183767Z 1.2 "Android" means the Android software stack for devices, as made available under the Android Open Source Project, which is located at the following URL: http://source.android.com/, as updated from time to time.
2026-12-16T20:08:10.2184155Z 
2026-12-16T20:08:10.2184849Z 1.3 A "compatible implementation" means any Android device that (i) complies with the Android Compatibility Definition document, which can be found at the Android compatibility website (http://source.android.com/compatibility) and which may be updated from time to time; and (ii) successfully passes the Android Compatibility Test Suite (CTS).
2026-12-16T20:08:10.2185463Z 
2026-12-16T20:08:10.2185825Z 1.4 "Google" means Google Inc., a Delaware corporation with principal place of business at 1600 Amphitheatre Parkway, Mountain View, CA 94043, United States.
2026-12-16T20:08:10.2186128Z 
2026-12-16T20:08:10.2186131Z 
2026-12-16T20:08:10.2186204Z 2. Accepting the License Agreement
2026-12-16T20:08:10.2186313Z 
2026-12-16T20:08:10.2186546Z 2.1 In order to use the SDK, you must first agree to the License Agreement. You may not use the SDK if you do not accept the License Agreement.
2026-12-16T20:08:10.2186817Z 
2026-12-16T20:08:10.2186958Z 2.2 By clicking to accept, you hereby agree to the terms of the License Agreement.
2026-12-16T20:08:10.2187136Z 
2026-12-16T20:08:10.2187570Z 2.3 You may not use the SDK and may not accept the License Agreement if you are a person barred from receiving the SDK under the laws of the United States or other countries, including the country in which you are resident or from which you use the SDK.
2026-12-16T20:08:10.2188064Z 
2026-12-16T20:08:10.2188787Z 2.4 If you are agreeing to be bound by the License Agreement on behalf of your employer or other entity, you represent and warrant that you have full legal authority to bind your employer or such entity to the License Agreement. If you do not have the requisite authority, you may not accept the License Agreement or use the SDK on behalf of your employer or other entity.
2026-12-16T20:08:10.2189778Z 
2026-12-16T20:08:10.2189782Z 
2026-12-16T20:08:10.2189854Z 3. SDK License from Google
2026-12-16T20:08:10.2189943Z 
2026-12-16T20:08:10.2190409Z 3.1 Subject to the terms of the License Agreement, Google grants you a limited, worldwide, royalty-free, non-assignable, non-exclusive, and non-sublicensable license to use the SDK solely to develop applications for compatible implementations of Android.
2026-12-16T20:08:10.2190881Z 
2026-12-16T20:08:10.2191471Z 3.2 You may not use this SDK to develop applications for other platforms (including non-compatible implementations of Android) or to develop another SDK. You are of course free to develop applications for other platforms, including non-compatible implementations of Android, provided that this SDK is not used for that purpose.
2026-12-16T20:08:10.2195957Z 
2026-12-16T20:08:10.2197054Z 3.3 You agree that Google or third parties own all legal right, title and interest in and to the SDK, including any Intellectual Property Rights that subsist in the SDK. "Intellectual Property Rights" means any and all rights under patent law, copyright law, trade secret law, trademark law, and any and all other proprietary rights. Google reserves all rights not expressly granted to you.
2026-12-16T20:08:10.2198149Z 
2026-12-16T20:08:10.2199113Z 3.4 You may not use the SDK for any purpose not expressly permitted by the License Agreement. Except to the extent required by applicable third party licenses, you may not copy (except for backup purposes), modify, adapt, redistribute, decompile, reverse engineer, disassemble, or create derivative works of the SDK or any part of the SDK.
2026-12-16T20:08:10.2200084Z 
2026-12-16T20:08:10.2200669Z 3.5 Use, reproduction and distribution of components of the SDK licensed under an open source software license are governed solely by the terms of that open source software license and not the License Agreement.
2026-12-16T20:08:10.2201295Z 
2026-12-16T20:08:10.2202470Z 3.6 You agree that the form and nature of the SDK that Google provides may change without prior notice to you and that future versions of the SDK may be incompatible with applications developed on previous versions of the SDK. You agree that Google may stop (permanently or temporarily) providing the SDK (or any features within the SDK) to you or to users generally at Google's sole discretion, without prior notice to you.
2026-12-16T20:08:10.2203645Z 
2026-12-16T20:08:10.2204114Z 3.7 Nothing in the License Agreement gives you a right to use any of Google's trade names, trademarks, service marks, logos, domain names, or other distinctive brand features.
2026-12-16T20:08:10.2204630Z 
2026-12-16T20:08:10.2205421Z 3.8 You agree that you will not remove, obscure, or alter any proprietary rights notices (including copyright and trademark notices) that may be affixed to or contained within the SDK.
2026-12-16T20:08:10.2205984Z 
2026-12-16T20:08:10.2205989Z 
2026-12-16T20:08:10.2206080Z 4. Use of the SDK by You
2026-12-16T20:08:10.2206218Z 
2026-12-16T20:08:10.2206963Z 4.1 Google agrees that it obtains no right, title or interest from you (or your licensors) under the License Agreement in or to any software applications that you develop using the SDK, including any intellectual property rights that subsist in those applications.
2026-12-16T20:08:10.2207732Z 
2026-12-16T20:08:10.2208731Z 4.2 You agree to use the SDK and write applications only for purposes that are permitted by (a) the License Agreement and (b) any applicable law, regulation or generally accepted practices or guidelines in the relevant jurisdictions (including any laws regarding the export of data or software to and from the United States or other relevant countries).
2026-12-16T20:08:10.2209742Z 
2026-12-16T20:08:10.2211990Z 4.3 You agree that if you use the SDK to develop applications for general public users, you will protect the privacy and legal rights of those users. If the users provide you with user names, passwords, or other login information or personal information, you must make the users aware that the information will be available to your application, and you must provide legally adequate privacy notice and protection for those users. If your application stores personal or sensitive information provided by users, it must do so securely. If the user provides your application with Google Account information, your application may only use that information to access the user's Google Account when, and for the limited purposes for which, the user has given you permission to do so.
2026-12-16T20:08:10.2214164Z 
2026-12-16T20:08:10.2215312Z 4.4 You agree that you will not engage in any activity with the SDK, including the development or distribution of an application, that interferes with, disrupts, damages, or accesses in an unauthorized manner the servers, networks, or other properties or services of any third party including, but not limited to, Google or any mobile communications carrier.
2026-12-16T20:08:10.2216451Z 
2026-12-16T20:08:10.2217427Z 4.5 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any data, content, or resources that you create, transmit or display through Android and/or applications for Android, and for the consequences of your actions (including any loss or damage which Google may suffer) by doing so.
2026-12-16T20:08:10.2218420Z 
2026-12-16T20:08:10.2219538Z 4.6 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any breach of your obligations under the License Agreement, any applicable third party contract or Terms of Service, or any applicable law or regulation, and for the consequences (including any loss or damage which Google or any third party may suffer) of any such breach.
2026-12-16T20:08:10.2220647Z 
2026-12-16T20:08:10.2221992Z 4.7 This software enables the execution of intellectual property owned by Arm Limited. You agree that your use of the software, that allows execution of ARM Instruction Set Architecture (“ISA”) compliant executables for application development and debug only on x86 desktop, laptop, customer on-premise servers, and customer-procured cloud-based environments.
2026-12-16T20:08:10.2223026Z 
2026-12-16T20:08:10.2223125Z 5. Your Developer Credentials
2026-12-16T20:08:10.2223275Z 
2026-12-16T20:08:10.2224077Z 5.1 You agree that you are responsible for maintaining the confidentiality of any developer credentials that may be issued to you by Google or which you may choose yourself and that you will be solely responsible for all applications that are developed under your developer credentials.
2026-12-16T20:08:10.2225006Z 
2026-12-16T20:08:10.2225103Z 6. Privacy and Information
2026-12-16T20:08:10.2225247Z 
2026-12-16T20:08:10.2226716Z 6.1 In order to continually innovate and improve the SDK, Google may collect certain usage statistics from the software including but not limited to a unique identifier, associated IP address, version number of the software, and information on which tools and/or services in the SDK are being used and how they are being used. Before any of this information is collected, the SDK will notify you and seek your consent. If you withhold consent, the information will not be collected.
2026-12-16T20:08:10.2228059Z 
2026-12-16T20:08:10.2228406Z 6.2 The data collected is examined in the aggregate to improve the SDK and is maintained in accordance with Google's Privacy Policy.
2026-12-16T20:08:10.2228811Z 
2026-12-16T20:08:10.2228816Z 
2026-12-16T20:08:10.2228916Z 7. Third Party Applications
2026-12-16T20:08:10.2229056Z 
2026-12-16T20:08:10.2230735Z 7.1 If you use the SDK to run applications developed by a third party or that access data, content or resources provided by a third party, you agree that Google is not responsible for those applications, data, content, or resources. You understand that all data, content or resources which you may access through such third party applications are the sole responsibility of the person from which they originated and that Google is not liable for any loss or damage that you may experience as a result of the use or access of any of those third party applications, data, content, or resources.
2026-12-16T20:08:10.2232430Z 
2026-12-16T20:08:10.2233810Z 7.2 You should be aware the data, content, and resources presented to you through such a third party application may be protected by intellectual property rights which are owned by the providers (or by other persons or companies on their behalf). You may not modify, rent, lease, loan, sell, distribute or create derivative works based on these data, content, or resources (either in whole or in part) unless you have been specifically given permission to do so by the relevant owners.
2026-12-16T20:08:10.2235286Z 
2026-12-16T20:08:10.2236061Z 7.3 You acknowledge that your use of such third party applications, data, content, or resources may be subject to separate terms between you and the relevant third party. In that case, the License Agreement does not affect your legal relationship with these third parties.
2026-12-16T20:08:10.2236962Z 
2026-12-16T20:08:10.2236973Z 
2026-12-16T20:08:10.2237063Z 8. Using Android APIs
2026-12-16T20:08:10.2237196Z 
2026-12-16T20:08:10.2237287Z 8.1 Google Data APIs
2026-12-16T20:08:10.2237405Z 
2026-12-16T20:08:10.2238807Z 8.1.1 If you use any API to retrieve data from Google, you acknowledge that the data may be protected by intellectual property rights which are owned by Google or those parties that provide the data (or by other persons or companies on their behalf). Your use of any such API may be subject to additional Terms of Service. You may not modify, rent, lease, loan, sell, distribute or create derivative works based on this data (either in whole or in part) unless allowed by the relevant Terms of Service.
2026-12-16T20:08:10.2240192Z 
2026-12-16T20:08:10.2242608Z 8.1.2 If you use any API to retrieve a user's data from Google, you acknowledge and agree that you shall retrieve data only with the user's explicit consent and only when, and for the limited purposes for which, the user has given you permission to do so. If you use the Android Recognition Service API, documented at the following URL: https://developer.android.com/reference/android/speech/RecognitionService, as updated from time to time, you acknowledge that the use of the API is subject to the Data Processing Addendum for Products where Google is a Data Processor, which is located at the following URL: https://privacy.google.com/businesses/gdprprocessorterms/, as updated from time to time. By clicking to accept, you hereby agree to the terms of the Data Processing Addendum for Products where Google is a Data Processor.
2026-12-16T20:08:10.2245316Z 
2026-12-16T20:08:10.2245321Z 
2026-12-16T20:08:10.2245435Z 9. Terminating the License Agreement
2026-12-16T20:08:10.2245707Z 
2026-12-16T20:08:10.2246013Z 9.1 The License Agreement will continue to apply until terminated by either you or Google as set out below.
2026-12-16T20:08:10.2246365Z 
2026-12-16T20:08:10.2246729Z 9.2 If you want to terminate the License Agreement, you may do so by ceasing your use of the SDK and any relevant developer credentials.
2026-12-16T20:08:10.2247134Z 
2026-12-16T20:08:10.2248959Z 9.3 Google may at any time, terminate the License Agreement with you if: (A) you have breached any provision of the License Agreement; or (B) Google is required to do so by law; or (C) the partner with whom Google offered certain parts of SDK (such as APIs) to you has terminated its relationship with Google or ceased to offer certain parts of the SDK to you; or (D) Google decides to no longer provide the SDK or certain parts of the SDK to users in the country in which you are resident or from which you use the service, or the provision of the SDK or certain SDK services to you by Google is, in Google's sole discretion, no longer commercially viable.
2026-12-16T20:08:10.2250717Z 
2026-12-16T20:08:10.2251971Z 9.4 When the License Agreement comes to an end, all of the legal rights, obligations and liabilities that you and Google have benefited from, been subject to (or which have accrued over time whilst the License Agreement has been in force) or which are expressed to continue indefinitely, shall be unaffected by this cessation, and the provisions of paragraph 14.7 shall continue to apply to such rights, obligations and liabilities indefinitely.
2026-12-16T20:08:10.2253209Z 
2026-12-16T20:08:10.2253213Z 
2026-12-16T20:08:10.2253317Z 10. DISCLAIMER OF WARRANTIES
2026-12-16T20:08:10.2253464Z 
2026-12-16T20:08:10.2253947Z 10.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT YOUR USE OF THE SDK IS AT YOUR SOLE RISK AND THAT THE SDK IS PROVIDED "AS IS" AND "AS AVAILABLE" WITHOUT WARRANTY OF ANY KIND FROM GOOGLE.
2026-12-16T20:08:10.2254468Z 
2026-12-16T20:08:10.2255306Z 10.2 YOUR USE OF THE SDK AND ANY MATERIAL DOWNLOADED OR OTHERWISE OBTAINED THROUGH THE USE OF THE SDK IS AT YOUR OWN DISCRETION AND RISK AND YOU ARE SOLELY RESPONSIBLE FOR ANY DAMAGE TO YOUR COMPUTER SYSTEM OR OTHER DEVICE OR LOSS OF DATA THAT RESULTS FROM SUCH USE.
2026-12-16T20:08:10.2256169Z 
2026-12-16T20:08:10.2256894Z 10.3 GOOGLE FURTHER EXPRESSLY DISCLAIMS ALL WARRANTIES AND CONDITIONS OF ANY KIND, WHETHER EXPRESS OR IMPLIED, INCLUDING, BUT NOT LIMITED TO THE IMPLIED WARRANTIES AND CONDITIONS OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NON-INFRINGEMENT.
2026-12-16T20:08:10.2257643Z 
2026-12-16T20:08:10.2257647Z 
2026-12-16T20:08:10.2257742Z 11. LIMITATION OF LIABILITY
2026-12-16T20:08:10.2257886Z 
2026-12-16T20:08:10.2259128Z 11.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT GOOGLE, ITS SUBSIDIARIES AND AFFILIATES, AND ITS LICENSORS SHALL NOT BE LIABLE TO YOU UNDER ANY THEORY OF LIABILITY FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, CONSEQUENTIAL OR EXEMPLARY DAMAGES THAT MAY BE INCURRED BY YOU, INCLUDING ANY LOSS OF DATA, WHETHER OR NOT GOOGLE OR ITS REPRESENTATIVES HAVE BEEN ADVISED OF OR SHOULD HAVE BEEN AWARE OF THE POSSIBILITY OF ANY SUCH LOSSES ARISING.
2026-12-16T20:08:10.2260359Z 
2026-12-16T20:08:10.2260364Z 
2026-12-16T20:08:10.2260453Z 12. Indemnification
2026-12-16T20:08:10.2260569Z 
2026-12-16T20:08:10.2262618Z 12.1 To the maximum extent permitted by law, you agree to defend, indemnify and hold harmless Google, its affiliates and their respective directors, officers, employees and agents from and against any and all claims, actions, suits or proceedings, as well as any and all losses, liabilities, damages, costs and expenses (including reasonable attorneys fees) arising out of or accruing from (a) your use of the SDK, (b) any application you develop on the SDK that infringes any copyright, trademark, trade secret, trade dress, patent or other intellectual property right of any person or defames any person or violates their rights of publicity or privacy, and (c) any non-compliance by you with the License Agreement.
2026-12-16T20:08:10.2264841Z 
2026-12-16T20:08:10.2264847Z 
2026-12-16T20:08:10.2264963Z 13. Changes to the License Agreement
2026-12-16T20:08:10.2265128Z 
2026-12-16T20:08:10.2265785Z 13.1 Google may make changes to the License Agreement as it distributes new versions of the SDK. When these changes are made, Google will make a new version of the License Agreement available on the website where the SDK is made available.
2026-12-16T20:08:10.2266480Z 
2026-12-16T20:08:10.2266485Z 
2026-12-16T20:08:10.2266579Z 14. General Legal Terms
2026-12-16T20:08:10.2266716Z 
2026-12-16T20:08:10.2267578Z 14.1 The License Agreement constitutes the whole legal agreement between you and Google and governs your use of the SDK (excluding any services which Google may provide to you under a separate written agreement), and completely replaces any prior agreements between you and Google in relation to the SDK.
2026-12-16T20:08:10.2268466Z 
2026-12-16T20:08:10.2269362Z 14.2 You agree that if Google does not exercise or enforce any legal right or remedy which is contained in the License Agreement (or which Google has the benefit of under any applicable law), this will not be taken to be a formal waiver of Google's rights and that those rights or remedies will still be available to Google.
2026-12-16T20:08:10.2270269Z 
2026-12-16T20:08:10.2271245Z 14.3 If any court of law, having the jurisdiction to decide on this matter, rules that any provision of the License Agreement is invalid, then that provision will be removed from the License Agreement without affecting the rest of the License Agreement. The remaining provisions of the License Agreement will continue to be valid and enforceable.
2026-12-16T20:08:10.2272232Z 
2026-12-16T20:08:10.2273504Z 14.4 You acknowledge and agree that each member of the group of companies of which Google is the parent shall be third party beneficiaries to the License Agreement and that such other companies shall be entitled to directly enforce, and rely upon, any provision of the License Agreement that confers a benefit on (or rights in favor of) them. Other than this, no other person or company shall be third party beneficiaries to the License Agreement.
2026-12-16T20:08:10.2275035Z 
2026-12-16T20:08:10.2275785Z 14.5 EXPORT RESTRICTIONS. THE SDK IS SUBJECT TO UNITED STATES EXPORT LAWS AND REGULATIONS. YOU MUST COMPLY WITH ALL DOMESTIC AND INTERNATIONAL EXPORT LAWS AND REGULATIONS THAT APPLY TO THE SDK. THESE LAWS INCLUDE RESTRICTIONS ON DESTINATIONS, END USERS AND END USE.
2026-12-16T20:08:10.2276553Z 
2026-12-16T20:08:10.2277531Z 14.6 The rights granted in the License Agreement may not be assigned or transferred by either you or Google without the prior written approval of the other party. Neither you nor Google shall be permitted to delegate their responsibilities or obligations under the License Agreement without the prior written approval of the other party.
2026-12-16T20:08:10.2278506Z 
2026-12-16T20:08:10.2280109Z 14.7 The License Agreement, and your relationship with Google under the License Agreement, shall be governed by the laws of the State of California without regard to its conflict of laws provisions. You and Google agree to submit to the exclusive jurisdiction of the courts located within the county of Santa Clara, California to resolve any legal matter arising from the License Agreement. Notwithstanding this, you agree that Google shall still be allowed to apply for injunctive remedies (or an equivalent type of urgent legal relief) in any jurisdiction.
2026-12-16T20:08:10.2281677Z 
2026-12-16T20:08:10.2281682Z 
2026-12-16T20:08:10.2281768Z January 16, 2019
2026-12-16T20:08:10.2281980Z ---------------------------------------
2026-12-16T20:08:10.2282218Z Accept? (y/N): 
2026-12-16T20:08:10.2282449Z 4/7: License android-sdk-preview-license:
2026-12-16T20:08:10.2282732Z ---------------------------------------
2026-12-16T20:08:10.2284090Z To get started with the Android SDK Preview, you must agree to the following terms and conditions. As described below, please note that this is a preview version of the Android SDK, subject to change, that you use at your own risk. The Android SDK Preview is not a stable release, and may contain errors and defects that can result in serious damage to your computer systems, devices and data.
2026-12-16T20:08:10.2285282Z 
2026-12-16T20:08:10.2285484Z This is the Android SDK Preview License Agreement (the "License Agreement").
2026-12-16T20:08:10.2285742Z 
2026-12-16T20:08:10.2285829Z 1. Introduction
2026-12-16T20:08:10.2285942Z 
2026-12-16T20:08:10.2287338Z 1.1 The Android SDK Preview (referred to in the License Agreement as the “Preview” and specifically including the Android system files, packaged APIs, and Preview library files, if and when they are made available) is licensed to you subject to the terms of the License Agreement. The License Agreement forms a legally binding contract between you and Google in relation to your use of the Preview.
2026-12-16T20:08:10.2288452Z 
2026-12-16T20:08:10.2289059Z 1.2 "Android" means the Android software stack for devices, as made available under the Android Open Source Project, which is located at the following URL: http://source.android.com/, as updated from time to time.
2026-12-16T20:08:10.2289690Z 
2026-12-16T20:08:10.2290126Z 1.3 "Google" means Google Inc., a Delaware corporation with principal place of business at 1600 Amphitheatre Parkway, Mountain View, CA 94043, United States.
2026-12-16T20:08:10.2290601Z 
2026-12-16T20:08:10.2290713Z 2. Accepting the License Agreement
2026-12-16T20:08:10.2290873Z 
2026-12-16T20:08:10.2291267Z 2.1 In order to use the Preview, you must first agree to the License Agreement. You may not use the Preview if you do not accept the License Agreement.
2026-12-16T20:08:10.2291709Z 
2026-12-16T20:08:10.2291989Z 2.2 By clicking to accept and/or using the Preview, you hereby agree to the terms of the License Agreement.
2026-12-16T20:08:10.2292320Z 
2026-12-16T20:08:10.2293046Z 2.3 You may not use the Preview and may not accept the License Agreement if you are a person barred from receiving the Preview under the laws of the United States or other countries including the country in which you are resident or from which you use the Preview.
2026-12-16T20:08:10.2293915Z 
2026-12-16T20:08:10.2295259Z 2.4 If you will use the Preview internally within your company or organization you agree to be bound by the License Agreement on behalf of your employer or other entity, and you represent and warrant that you have full legal authority to bind your employer or such entity to the License Agreement. If you do not have the requisite authority, you may not accept the License Agreement or use the Preview on behalf of your employer or other entity.
2026-12-16T20:08:10.2296503Z 
2026-12-16T20:08:10.2296612Z 3. Preview License from Google
2026-12-16T20:08:10.2296760Z 
2026-12-16T20:08:10.2297662Z 3.1 Subject to the terms of the License Agreement, Google grants you a royalty-free, non-assignable, non-exclusive, non-sublicensable, limited, revocable license to use the Preview, personally or internally within your company or organization, solely to develop applications to run on the Android platform.
2026-12-16T20:08:10.2298577Z 
2026-12-16T20:08:10.2299732Z 3.2 You agree that Google or third parties owns all legal right, title and interest in and to the Preview, including any Intellectual Property Rights that subsist in the Preview. "Intellectual Property Rights" means any and all rights under patent law, copyright law, trade secret law, trademark law, and any and all other proprietary rights. Google reserves all rights not expressly granted to you.
2026-12-16T20:08:10.2300870Z 
2026-12-16T20:08:10.2302702Z 3.3 You may not use the Preview for any purpose not expressly permitted by the License Agreement. Except to the extent required by applicable third party licenses, you may not: (a) copy (except for backup purposes), modify, adapt, redistribute, decompile, reverse engineer, disassemble, or create derivative works of the Preview or any part of the Preview; or (b) load any part of the Preview onto a mobile handset or any other hardware device except a personal computer, combine any part of the Preview with other software, or distribute any software or device incorporating a part of the Preview.
2026-12-16T20:08:10.2304390Z 
2026-12-16T20:08:10.2305229Z 3.4 You agree that you will not take any actions that may cause or result in the fragmentation of Android, including but not limited to distributing, participating in the creation of, or promoting in any way a software development kit derived from the Preview.
2026-12-16T20:08:10.2305977Z 
2026-12-16T20:08:10.2307193Z 3.5 Use, reproduction and distribution of components of the Preview licensed under an open source software license are governed solely by the terms of that open source software license and not the License Agreement. You agree to remain a licensee in good standing in regard to such open source software licenses under all the rights granted and to refrain from any actions that may terminate, suspend, or breach such rights.
2026-12-16T20:08:10.2308390Z 
2026-12-16T20:08:10.2309679Z 3.6 You agree that the form and nature of the Preview that Google provides may change without prior notice to you and that future versions of the Preview may be incompatible with applications developed on previous versions of the Preview. You agree that Google may stop (permanently or temporarily) providing the Preview (or any features within the Preview) to you or to users generally at Google's sole discretion, without prior notice to you.
2026-12-16T20:08:10.2310943Z 
2026-12-16T20:08:10.2311421Z 3.7 Nothing in the License Agreement gives you a right to use any of Google's trade names, trademarks, service marks, logos, domain names, or other distinctive brand features.
2026-12-16T20:08:10.2311942Z 
2026-12-16T20:08:10.2312468Z 3.8 You agree that you will not remove, obscure, or alter any proprietary rights notices (including copyright and trademark notices) that may be affixed to or contained within the Preview.
2026-12-16T20:08:10.2313041Z 
2026-12-16T20:08:10.2313147Z 4. Use of the Preview by You
2026-12-16T20:08:10.2313297Z 
2026-12-16T20:08:10.2314169Z 4.1 Google agrees that nothing in the License Agreement gives Google any right, title or interest from you (or your licensors) under the License Agreement in or to any software applications that you develop using the Preview, including any intellectual property rights that subsist in those applications.
2026-12-16T20:08:10.2315406Z 
2026-12-16T20:08:10.2316415Z 4.2 You agree to use the Preview and write applications only for purposes that are permitted by (a) the License Agreement, and (b) any applicable law, regulation or generally accepted practices or guidelines in the relevant jurisdictions (including any laws regarding the export of data or software to and from the United States or other relevant countries).
2026-12-16T20:08:10.2317429Z 
2026-12-16T20:08:10.2319506Z 4.3 You agree that if you use the Preview to develop applications, you will protect the privacy and legal rights of users. If users provide you with user names, passwords, or other login information or personal information, you must make the users aware that the information will be available to your application, and you must provide legally adequate privacy notice and protection for those users. If your application stores personal or sensitive information provided by users, it must do so securely. If users provide you with Google Account information, your application may only use that information to access the user's Google Account when, and for the limited purposes for which, each user has given you permission to do so.
2026-12-16T20:08:10.2321516Z 
2026-12-16T20:08:10.2322344Z 4.4 You agree that you will not engage in any activity with the Preview, including the development or distribution of an application, that interferes with, disrupts, damages, or accesses in an unauthorized manner the servers, networks, or other properties or services of Google or any third party.
2026-12-16T20:08:10.2323193Z 
2026-12-16T20:08:10.2324275Z 4.5 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any data, content, or resources that you create, transmit or display through Android and/or applications for Android, and for the consequences of your actions (including any loss or damage which Google may suffer) by doing so.
2026-12-16T20:08:10.2325353Z 
2026-12-16T20:08:10.2326451Z 4.6 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any breach of your obligations under the License Agreement, any applicable third party contract or Terms of Service, or any applicable law or regulation, and for the consequences (including any loss or damage which Google or any third party may suffer) of any such breach.
2026-12-16T20:08:10.2327546Z 
2026-12-16T20:08:10.2328902Z 4.7 The Preview is in development, and your testing and feedback are an important part of the development process. By using the Preview, you acknowledge that implementation of some features are still under development and that you should not rely on the Preview having the full functionality of a stable release. You agree not to publicly distribute or ship any application using this Preview as this Preview will no longer be supported after the official Android SDK is released.
2026-12-16T20:08:10.2330248Z 
2026-12-16T20:08:10.2330358Z 5. Your Developer Credentials
2026-12-16T20:08:10.2330504Z 
2026-12-16T20:08:10.2331378Z 5.1 You agree that you are responsible for maintaining the confidentiality of any developer credentials that may be issued to you by Google or which you may choose yourself and that you will be solely responsible for all applications that are developed under your developer credentials.
2026-12-16T20:08:10.2332219Z 
2026-12-16T20:08:10.2332321Z 6. Privacy and Information
2026-12-16T20:08:10.2332458Z 
2026-12-16T20:08:10.2333876Z 6.1 In order to continually innovate and improve the Preview, Google may collect certain usage statistics from the software including but not limited to a unique identifier, associated IP address, version number of the software, and information on which tools and/or services in the Preview are being used and how they are being used. Before any of this information is collected, the Preview will notify you and seek your consent. If you withhold consent, the information will not be collected.
2026-12-16T20:08:10.2335496Z 
2026-12-16T20:08:10.2336030Z 6.2 The data collected is examined in the aggregate to improve the Preview and is maintained in accordance with Google's Privacy Policy located at http://www.google.com/policies/privacy/.
2026-12-16T20:08:10.2336593Z 
2026-12-16T20:08:10.2336703Z 7. Third Party Applications
2026-12-16T20:08:10.2336849Z 
2026-12-16T20:08:10.2338558Z 7.1 If you use the Preview to run applications developed by a third party or that access data, content or resources provided by a third party, you agree that Google is not responsible for those applications, data, content, or resources. You understand that all data, content or resources which you may access through such third party applications are the sole responsibility of the person from which they originated and that Google is not liable for any loss or damage that you may experience as a result of the use or access of any of those third party applications, data, content, or resources.
2026-12-16T20:08:10.2340209Z 
2026-12-16T20:08:10.2341579Z 7.2 You should be aware the data, content, and resources presented to you through such a third party application may be protected by intellectual property rights which are owned by the providers (or by other persons or companies on their behalf). You may not modify, rent, lease, loan, sell, distribute or create derivative works based on these data, content, or resources (either in whole or in part) unless you have been specifically given permission to do so by the relevant owners.
2026-12-16T20:08:10.2342927Z 
2026-12-16T20:08:10.2343507Z 7.3 You acknowledge that your use of such third party applications, data, content, or resources may be subject to separate terms between you and the relevant third party.
2026-12-16T20:08:10.2344017Z 
2026-12-16T20:08:10.2344108Z 8. Using Google APIs
2026-12-16T20:08:10.2344236Z 
2026-12-16T20:08:10.2344321Z 8.1 Google APIs
2026-12-16T20:08:10.2344428Z 
2026-12-16T20:08:10.2345953Z 8.1.1 If you use any API to retrieve data from Google, you acknowledge that the data may be protected by intellectual property rights which are owned by Google or those parties that provide the data (or by other persons or companies on their behalf). Your use of any such API may be subject to additional Terms of Service. You may not modify, rent, lease, loan, sell, distribute or create derivative works based on this data (either in whole or in part) unless allowed by the relevant Terms of Service.
2026-12-16T20:08:10.2347323Z 
2026-12-16T20:08:10.2348024Z 8.1.2 If you use any API to retrieve a user's data from Google, you acknowledge and agree that you shall retrieve data only with the user's explicit consent and only when, and for the limited purposes for which, the user has given you permission to do so.
2026-12-16T20:08:10.2348747Z 
2026-12-16T20:08:10.2348857Z 9. Terminating the License Agreement
2026-12-16T20:08:10.2349025Z 
2026-12-16T20:08:10.2349316Z 9.1 the License Agreement will continue to apply until terminated by either you or Google as set out below.
2026-12-16T20:08:10.2349658Z 
2026-12-16T20:08:10.2350025Z 9.2 If you want to terminate the License Agreement, you may do so by ceasing your use of the Preview and any relevant developer credentials.
2026-12-16T20:08:10.2350446Z 
2026-12-16T20:08:10.2350723Z 9.3 Google may at any time, terminate the License Agreement, with or without cause, upon notice to you.
2026-12-16T20:08:10.2351050Z 
2026-12-16T20:08:10.2351983Z 9.4 The License Agreement will automatically terminate without notice or other action upon the earlier of: (A) when Google ceases to provide the Preview or certain parts of the Preview to users in the country in which you are resident or from which you use the service; and (B) Google issues a final release version of the Android SDK.
2026-12-16T20:08:10.2352912Z 
2026-12-16T20:08:10.2353689Z 9.5 When the License Agreement is terminated, the license granted to you in the License Agreement will terminate, you will immediately cease all use of the Preview, and the provisions of paragraphs 10, 11, 12 and 14 shall survive indefinitely.
2026-12-16T20:08:10.2354607Z 
2026-12-16T20:08:10.2354785Z 10. DISCLAIMERS
2026-12-16T20:08:10.2354942Z 
2026-12-16T20:08:10.2355529Z 10.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT YOUR USE OF THE PREVIEW IS AT YOUR SOLE RISK AND THAT THE PREVIEW IS PROVIDED "AS IS" AND "AS AVAILABLE" WITHOUT WARRANTY OF ANY KIND FROM GOOGLE.
2026-12-16T20:08:10.2356085Z 
2026-12-16T20:08:10.2357641Z 10.2 YOUR USE OF THE PREVIEW AND ANY MATERIAL DOWNLOADED OR OTHERWISE OBTAINED THROUGH THE USE OF THE PREVIEW IS AT YOUR OWN DISCRETION AND RISK AND YOU ARE SOLELY RESPONSIBLE FOR ANY DAMAGE TO YOUR COMPUTER SYSTEM OR OTHER DEVICE OR LOSS OF DATA THAT RESULTS FROM SUCH USE. WITHOUT LIMITING THE FOREGOING, YOU UNDERSTAND THAT THE PREVIEW IS NOT A STABLE RELEASE AND MAY CONTAIN ERRORS, DEFECTS AND SECURITY VULNERABILITIES THAT CAN RESULT IN SIGNIFICANT DAMAGE, INCLUDING THE COMPLETE, IRRECOVERABLE LOSS OF USE OF YOUR COMPUTER SYSTEM OR OTHER DEVICE.
2026-12-16T20:08:10.2359165Z 
2026-12-16T20:08:10.2359881Z 10.3 GOOGLE FURTHER EXPRESSLY DISCLAIMS ALL WARRANTIES AND CONDITIONS OF ANY KIND, WHETHER EXPRESS OR IMPLIED, INCLUDING, BUT NOT LIMITED TO THE IMPLIED WARRANTIES AND CONDITIONS OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NON-INFRINGEMENT.
2026-12-16T20:08:10.2360623Z 
2026-12-16T20:08:10.2360718Z 11. LIMITATION OF LIABILITY
2026-12-16T20:08:10.2360863Z 
2026-12-16T20:08:10.2362200Z 11.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT GOOGLE, ITS SUBSIDIARIES AND AFFILIATES, AND ITS LICENSORS SHALL NOT BE LIABLE TO YOU UNDER ANY THEORY OF LIABILITY FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, CONSEQUENTIAL OR EXEMPLARY DAMAGES THAT MAY BE INCURRED BY YOU, INCLUDING ANY LOSS OF DATA, WHETHER OR NOT GOOGLE OR ITS REPRESENTATIVES HAVE BEEN ADVISED OF OR SHOULD HAVE BEEN AWARE OF THE POSSIBILITY OF ANY SUCH LOSSES ARISING.
2026-12-16T20:08:10.2363423Z 
2026-12-16T20:08:10.2363504Z 12. Indemnification
2026-12-16T20:08:10.2363626Z 
2026-12-16T20:08:10.2366041Z 12.1 To the maximum extent permitted by law, you agree to defend, indemnify and hold harmless Google, its affiliates and their respective directors, officers, employees and agents from and against any and all claims, actions, suits or proceedings, as well as any and all losses, liabilities, damages, costs and expenses (including reasonable attorneys’ fees) arising out of or accruing from (a) your use of the Preview, (b) any application you develop on the Preview that infringes any Intellectual Property Rights of any person or defames any person or violates their rights of publicity or privacy, and (c) any non-compliance by you of the License Agreement.
2026-12-16T20:08:10.2367896Z 
2026-12-16T20:08:10.2368011Z 13. Changes to the License Agreement
2026-12-16T20:08:10.2368178Z 
2026-12-16T20:08:10.2368870Z 13.1 Google may make changes to the License Agreement as it distributes new versions of the Preview. When these changes are made, Google will make a new version of the License Agreement available on the website where the Preview is made available.
2026-12-16T20:08:10.2369595Z 
2026-12-16T20:08:10.2369692Z 14. General Legal Terms
2026-12-16T20:08:10.2369818Z 
2026-12-16T20:08:10.2370724Z 14.1 the License Agreement constitutes the whole legal agreement between you and Google and governs your use of the Preview (excluding any services which Google may provide to you under a separate written agreement), and completely replaces any prior agreements between you and Google in relation to the Preview.
2026-12-16T20:08:10.2371630Z 
2026-12-16T20:08:10.2372516Z 14.2 You agree that if Google does not exercise or enforce any legal right or remedy which is contained in the License Agreement (or which Google has the benefit of under any applicable law), this will not be taken to be a formal waiver of Google's rights and that those rights or remedies will still be available to Google.
2026-12-16T20:08:10.2373529Z 
2026-12-16T20:08:10.2374518Z 14.3 If any court of law, having the jurisdiction to decide on this matter, rules that any provision of the License Agreement is invalid, then that provision will be removed from the License Agreement without affecting the rest of the License Agreement. The remaining provisions of the License Agreement will continue to be valid and enforceable.
2026-12-16T20:08:10.2375617Z 
2026-12-16T20:08:10.2376861Z 14.4 You acknowledge and agree that each member of the group of companies of which Google is the parent shall be third party beneficiaries to the License Agreement and that such other companies shall be entitled to directly enforce, and rely upon, any provision of the License Agreement that confers a benefit on (or rights in favor of) them. Other than this, no other person or company shall be third party beneficiaries to the License Agreement.
2026-12-16T20:08:10.2378177Z 
2026-12-16T20:08:10.2378957Z 14.5 EXPORT RESTRICTIONS. THE PREVIEW IS SUBJECT TO UNITED STATES EXPORT LAWS AND REGULATIONS. YOU MUST COMPLY WITH ALL DOMESTIC AND INTERNATIONAL EXPORT LAWS AND REGULATIONS THAT APPLY TO THE PREVIEW. THESE LAWS INCLUDE RESTRICTIONS ON DESTINATIONS, END USERS AND END USE.
2026-12-16T20:08:10.2379764Z 
2026-12-16T20:08:10.2380663Z 14.6 The License Agreement may not be assigned or transferred by you without the prior written approval of Google, and any attempted assignment without such approval will be void. You shall not delegate your responsibilities or obligations under the License Agreement without the prior written approval of Google.
2026-12-16T20:08:10.2381572Z 
2026-12-16T20:08:10.2383301Z 14.7 The License Agreement, and your relationship with Google under the License Agreement, shall be governed by the laws of the State of California without regard to its conflict of laws provisions. You and Google agree to submit to the exclusive jurisdiction of the courts located within the county of Santa Clara, California to resolve any legal matter arising from the License Agreement. Notwithstanding this, you agree that Google shall still be allowed to apply for injunctive remedies (or an equivalent type of urgent legal relief) in any jurisdiction.
2026-12-16T20:08:10.2384975Z 
2026-12-16T20:08:10.2385056Z June 2014.
2026-12-16T20:08:10.2385254Z ---------------------------------------
2026-12-16T20:08:10.2385501Z Accept? (y/N): 
2026-12-16T20:08:10.2385716Z 5/7: License google-gdk-license:
2026-12-16T20:08:10.2385964Z ---------------------------------------
2026-12-16T20:08:10.2386296Z This is a Developer Preview of the GDK that is subject to change.
2026-12-16T20:08:10.2386525Z 
2026-12-16T20:08:10.2386619Z Terms and Conditions
2026-12-16T20:08:10.2386744Z 
2026-12-16T20:08:10.2386879Z This is the Glass Development Kit License Agreement.
2026-12-16T20:08:10.2387083Z 
2026-12-16T20:08:10.2387165Z 1. Introduction
2026-12-16T20:08:10.2387279Z 
2026-12-16T20:08:10.2388392Z 1.1 The Glass Development Kit (referred to in this License Agreement as the "GDK" and specifically including the Android system files, packaged APIs, and GDK library files, if and when they are made available) is licensed to you subject to the terms of this License Agreement. This License Agreement forms a legally binding contract between you and Google in relation to your use of the GDK.
2026-12-16T20:08:10.2389486Z 
2026-12-16T20:08:10.2389707Z 1.2 "Glass" means Glass devices and the Glass software stack for use on Glass devices.
2026-12-16T20:08:10.2389985Z 
2026-12-16T20:08:10.2389989Z 
2026-12-16T20:08:10.2390562Z 1.3 "Android" means the Android software stack for devices, as made available under the Android Open Source Project, which is located at the following URL: http://source.android.com/, as updated from time to time.
2026-12-16T20:08:10.2391170Z 
2026-12-16T20:08:10.2391603Z 1.4 "Google" means Google Inc., a Delaware corporation with principal place of business at 1600 Amphitheatre Parkway, Mountain View, CA 94043, United States.
2026-12-16T20:08:10.2392189Z 
2026-12-16T20:08:10.2392294Z 2. Accepting this License Agreement
2026-12-16T20:08:10.2392456Z 
2026-12-16T20:08:10.2392829Z 2.1 In order to use the GDK, you must first agree to this License Agreement. You may not use the GDK if you do not accept this License Agreement.
2026-12-16T20:08:10.2393240Z 
2026-12-16T20:08:10.2393453Z 2.2 By clicking to accept, you hereby agree to the terms of this License Agreement.
2026-12-16T20:08:10.2393725Z 
2026-12-16T20:08:10.2394402Z 2.3 You may not use the GDK and may not accept the License Agreement if you are a person barred from receiving the GDK under the laws of the United States or other countries including the country in which you are resident or from which you use the GDK.
2026-12-16T20:08:10.2395212Z 
2026-12-16T20:08:10.2396238Z 2.4 If you are agreeing to be bound by this License Agreement on behalf of your employer or other entity, you represent and warrant that you have full legal authority to bind your employer or such entity to this License Agreement. If you do not have the requisite authority, you may not accept the License Agreement or use the GDK on behalf of your employer or other entity.
2026-12-16T20:08:10.2397263Z 
2026-12-16T20:08:10.2397361Z 3. GDK License from Google
2026-12-16T20:08:10.2397493Z 
2026-12-16T20:08:10.2398169Z 3.1 Subject to the terms of this License Agreement, Google grants you a limited, worldwide, royalty-free, non-assignable and non-exclusive license to use the GDK solely to develop applications to run on the Glass platform for Glass devices.
2026-12-16T20:08:10.2398868Z 
2026-12-16T20:08:10.2400071Z 3.2 You agree that Google or third parties own all legal right, title and interest in and to the GDK, including any Intellectual Property Rights that subsist in the GDK. "Intellectual Property Rights" means any and all rights under patent law, copyright law, trade secret law, trademark law, and any and all other proprietary rights. Google reserves all rights not expressly granted to you.
2026-12-16T20:08:10.2401149Z 
2026-12-16T20:08:10.2402859Z 3.3 You may not use the GDK for any purpose not expressly permitted by this License Agreement. Except to the extent required by applicable third party licenses, you may not: (a) copy (except for backup purposes), modify, adapt, redistribute, decompile, reverse engineer, disassemble, or create derivative works of the GDK or any part of the GDK; or (b) load any part of the GDK onto a mobile handset or wearable computing device or any other hardware device except a Glass device personal computer, combine any part of the GDK with other software, or distribute any software or device incorporating a part of the GDK.
2026-12-16T20:08:10.2404529Z 
2026-12-16T20:08:10.2405380Z 3.4 You agree that you will not take any actions that may cause or result in the fragmentation of Glass, including but not limited to distributing, participating in the creation of, or promoting in any way a software development kit derived from the GDK.
2026-12-16T20:08:10.2406112Z 
2026-12-16T20:08:10.2406701Z 3.5 Use, reproduction and distribution of components of the GDK licensed under an open source software license are governed solely by the terms of that open source software license and not this License Agreement.
2026-12-16T20:08:10.2407325Z 
2026-12-16T20:08:10.2408502Z 3.6 You agree that the form and nature of the GDK that Google provides may change without prior notice to you and that future versions of the GDK may be incompatible with applications developed on previous versions of the GDK. You agree that Google may stop (permanently or temporarily) providing the GDK (or any features within the GDK) to you or to users generally at Google's sole discretion, without prior notice to you.
2026-12-16T20:08:10.2409681Z 
2026-12-16T20:08:10.2410161Z 3.7 Nothing in this License Agreement gives you a right to use any of Google's trade names, trademarks, service marks, logos, domain names, or other distinctive brand features.
2026-12-16T20:08:10.2410674Z 
2026-12-16T20:08:10.2411193Z 3.8 You agree that you will not remove, obscure, or alter any proprietary rights notices (including copyright and trademark notices) that may be affixed to or contained within the GDK.
2026-12-16T20:08:10.2411858Z 
2026-12-16T20:08:10.2411862Z 
2026-12-16T20:08:10.2412877Z 3.9 Your use of any Android system files, packaged APIs, or other components of the GDK which are part of the Android Software Development Kit is subject to the terms of the Android Software Development Kit License Agreement located at http://developer.android.com/sdk/terms.html. These terms are hereby incorporated by reference into this License Agreement.
2026-12-16T20:08:10.2413899Z 
2026-12-16T20:08:10.2413990Z 4. Use of the GDK by You
2026-12-16T20:08:10.2414125Z 
2026-12-16T20:08:10.2414968Z 4.1 Google agrees that it obtains no right, title or interest from you (or your licensors) under this License Agreement in or to any software applications that you develop using the GDK, including any intellectual property rights that subsist in those applications.
2026-12-16T20:08:10.2415731Z 
2026-12-16T20:08:10.2417224Z 4.2 You agree to use the GDK and write applications only for purposes that are permitted by (a) this License Agreement, (b) the Glass Platform Developer Policies (located at https://developers.google.com/glass/policies, and hereby incorporated into this License Agreement by reference), and (c) any applicable law, regulation or generally accepted practices or guidelines in the relevant jurisdictions (including any laws regarding the export of data or software to and from the United States or other relevant countries).
2026-12-16T20:08:10.2418694Z 
2026-12-16T20:08:10.2421030Z 4.3 You agree that if you use the GDK to develop applications for general public users, you will protect the privacy and legal rights of those users. If the users provide you with user names, passwords, or other login information or personal information, you must make the users aware that the information will be available to your application, and you must provide legally adequate privacy notice and protection for those users. If your application stores personal or sensitive information provided by users, it must do so securely. If the user provides your application with Google Account information, your application may only use that information to access the user's Google Account when, and for the limited purposes for which, the user has given you permission to do so.
2026-12-16T20:08:10.2423186Z 
2026-12-16T20:08:10.2424089Z 4.4 You agree that you will not engage in any activity with the GDK, including the development or distribution of an application, that interferes with, disrupts, damages, or accesses in an unauthorized manner the servers, networks, or other properties or services of any third party including, but not limited to, Google.
2026-12-16T20:08:10.2425089Z 
2026-12-16T20:08:10.2426028Z 4.5 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any data, content, or resources that you create, transmit or display through Glass and/or applications for Glass, and for the consequences of your actions (including any loss or damage which Google may suffer) by doing so.
2026-12-16T20:08:10.2426984Z 
2026-12-16T20:08:10.2428070Z 4.6 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any breach of your obligations under this License Agreement, any applicable third party contract or Terms of Service, or any applicable law or regulation, and for the consequences (including any loss or damage which Google or any third party may suffer) of any such breach.
2026-12-16T20:08:10.2429154Z 
2026-12-16T20:08:10.2429158Z 
2026-12-16T20:08:10.2430193Z 4.7 The GDK is in development, and your testing and feedback are an important part of the development process. By using the GDK, you acknowledge that implementation of some features are still under development and that you should not rely on the GDK, Glass devices, Glass system software, Google Mirror API, or Glass services having the full functionality of a stable release.
2026-12-16T20:08:10.2431382Z 
2026-12-16T20:08:10.2431481Z 5. Your Developer Credentials
2026-12-16T20:08:10.2431631Z 
2026-12-16T20:08:10.2432424Z 5.1 You agree that you are responsible for maintaining the confidentiality of any developer credentials that may be issued to you by Google or which you may choose yourself and that you will be solely responsible for all applications that are developed under your developer credentials.
2026-12-16T20:08:10.2433232Z 
2026-12-16T20:08:10.2433325Z 6. Privacy and Information
2026-12-16T20:08:10.2433464Z 
2026-12-16T20:08:10.2433468Z 
2026-12-16T20:08:10.2434880Z 6.1 In order to continually innovate and improve the GDK, Google may collect certain usage statistics from the software including but not limited to a unique identifier, associated IP address, version number of the software, and information on which tools and/or services in the GDK are being used and how they are being used. Before any of this information is collected, the GDK will notify you and seek your consent. If you withhold consent, the information will not be collected.
2026-12-16T20:08:10.2436188Z 
2026-12-16T20:08:10.2436531Z 6.2 The data collected is examined in the aggregate to improve the GDK and is maintained in accordance with Google's Privacy Policy.
2026-12-16T20:08:10.2436929Z 
2026-12-16T20:08:10.2437031Z 7. Third Party Applications
2026-12-16T20:08:10.2437169Z 
2026-12-16T20:08:10.2438943Z 7.1 If you use the GDK to run applications developed by a third party or that access data, content or resources provided by a third party, you agree that Google is not responsible for those applications, data, content, or resources. You understand that all data, content or resources which you may access through such third party applications are the sole responsibility of the person from which they originated and that Google is not liable for any loss or damage that you may experience as a result of the use or access of any of those third party applications, data, content, or resources.
2026-12-16T20:08:10.2440528Z 
2026-12-16T20:08:10.2441920Z 7.2 You should be aware the data, content, and resources presented to you through such a third party application may be protected by intellectual property rights which are owned by the providers (or by other persons or companies on their behalf). You may not modify, rent, lease, loan, sell, distribute or create derivative works based on these data, content, or resources (either in whole or in part) unless you have been specifically given permission to do so by the relevant owners.
2026-12-16T20:08:10.2443251Z 
2026-12-16T20:08:10.2444015Z 7.3 You acknowledge that your use of such third party applications, data, content, or resources may be subject to separate terms between you and the relevant third party. In that case, this License Agreement does not affect your legal relationship with these third parties.
2026-12-16T20:08:10.2444914Z 
2026-12-16T20:08:10.2445003Z 8. Using Google APIs
2026-12-16T20:08:10.2445136Z 
2026-12-16T20:08:10.2445220Z 8.1 Google APIs
2026-12-16T20:08:10.2445335Z 
2026-12-16T20:08:10.2446718Z 8.1.1 If you use any API to retrieve data from Google, you acknowledge that the data may be protected by intellectual property rights which are owned by Google or those parties that provide the data (or by other persons or companies on their behalf). Your use of any such API may be subject to additional Terms of Service. You may not modify, rent, lease, loan, sell, distribute or create derivative works based on this data (either in whole or in part) unless allowed by the relevant Terms of Service.
2026-12-16T20:08:10.2448072Z 
2026-12-16T20:08:10.2448761Z 8.1.2 If you use any API to retrieve a user's data from Google, you acknowledge and agree that you shall retrieve data only with the user's explicit consent and only when, and for the limited purposes for which, the user has given you permission to do so.
2026-12-16T20:08:10.2449450Z 
2026-12-16T20:08:10.2449570Z 9. Terminating this License Agreement
2026-12-16T20:08:10.2449739Z 
2026-12-16T20:08:10.2450156Z 9.1 This License Agreement will continue to apply until terminated by either you or Google as set out below.
2026-12-16T20:08:10.2450497Z 
2026-12-16T20:08:10.2450844Z 9.2 If you want to terminate this License Agreement, you may do so by ceasing your use of the GDK and any relevant developer credentials.
2026-12-16T20:08:10.2451239Z 
2026-12-16T20:08:10.2453005Z 9.3 Google may at any time, terminate this License Agreement with you if: (A) you have breached any provision of this License Agreement; or (B) Google is required to do so by law; or (C) the partner with whom Google offered certain parts of GDK (such as APIs) to you has terminated its relationship with Google or ceased to offer certain parts of the GDK to you; or (D) Google decides to no longer provide the GDK or certain parts of the GDK to users in the country in which you are resident or from which you use the service, or the provision of the GDK or certain GDK services to you by Google is, in Google's sole discretion, no longer commercially viable.
2026-12-16T20:08:10.2454641Z 
2026-12-16T20:08:10.2456070Z 9.4 When this License Agreement comes to an end, all of the legal rights, obligations and liabilities that you and Google have benefited from, been subject to (or which have accrued over time whilst this License Agreement has been in force) or which are expressed to continue indefinitely, shall be unaffected by this cessation, and the provisions of paragraph 14.7 shall continue to apply to such rights, obligations and liabilities indefinitely.
2026-12-16T20:08:10.2457128Z 
2026-12-16T20:08:10.2457199Z 10. DISCLAIMER OF WARRANTIES
2026-12-16T20:08:10.2457298Z 
2026-12-16T20:08:10.2457596Z 10.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT YOUR USE OF THE GDK IS AT YOUR SOLE RISK AND THAT THE GDK IS PROVIDED "AS IS" AND "AS AVAILABLE" WITHOUT WARRANTY OF ANY KIND FROM GOOGLE.
2026-12-16T20:08:10.2457918Z 
2026-12-16T20:08:10.2458469Z 10.2 YOUR USE OF THE GDK AND ANY MATERIAL DOWNLOADED OR OTHERWISE OBTAINED THROUGH THE USE OF THE GDK IS AT YOUR OWN DISCRETION AND RISK AND YOU ARE SOLELY RESPONSIBLE FOR ANY DAMAGE TO YOUR COMPUTER SYSTEM OR OTHER DEVICE OR LOSS OF DATA THAT RESULTS FROM SUCH USE.
2026-12-16T20:08:10.2458946Z 
2026-12-16T20:08:10.2459613Z 10.3 GOOGLE FURTHER EXPRESSLY DISCLAIMS ALL WARRANTIES AND CONDITIONS OF ANY KIND, WHETHER EXPRESS OR IMPLIED, INCLUDING, BUT NOT LIMITED TO THE IMPLIED WARRANTIES AND CONDITIONS OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NON-INFRINGEMENT.
2026-12-16T20:08:10.2460371Z 
2026-12-16T20:08:10.2460462Z 11. LIMITATION OF LIABILITY
2026-12-16T20:08:10.2460554Z 
2026-12-16T20:08:10.2461321Z 11.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT GOOGLE, ITS SUBSIDIARIES AND AFFILIATES, AND ITS LICENSORS SHALL NOT BE LIABLE TO YOU UNDER ANY THEORY OF LIABILITY FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, CONSEQUENTIAL OR EXEMPLARY DAMAGES THAT MAY BE INCURRED BY YOU, INCLUDING ANY LOSS OF DATA, WHETHER OR NOT GOOGLE OR ITS REPRESENTATIVES HAVE BEEN ADVISED OF OR SHOULD HAVE BEEN AWARE OF THE POSSIBILITY OF ANY SUCH LOSSES ARISING.
2026-12-16T20:08:10.2462078Z 
2026-12-16T20:08:10.2462136Z 12. Indemnification
2026-12-16T20:08:10.2462218Z 
2026-12-16T20:08:10.2463599Z 12.1 To the maximum extent permitted by law, you agree to defend, indemnify and hold harmless Google, its affiliates and their respective directors, officers, employees and agents from and against any and all claims, actions, suits or proceedings, as well as any and all losses, liabilities, damages, costs and expenses (including reasonable attorneys fees) arising out of or accruing from (a) your use of the GDK, (b) any application you develop on the GDK that infringes any copyright, trademark, trade secret, trade dress, patent or other intellectual property right of any person or defames any person or violates their rights of publicity or privacy, and (c) any non-compliance by you with this License Agreement.
2026-12-16T20:08:10.2464960Z 
2026-12-16T20:08:10.2465070Z 13. Changes to the License Agreement
2026-12-16T20:08:10.2465225Z 
2026-12-16T20:08:10.2465767Z 13.1 Google may make changes to the License Agreement as it distributes new versions of the GDK. When these changes are made, Google will make a new version of the License Agreement available on the website where the GDK is made available.
2026-12-16T20:08:10.2466191Z 
2026-12-16T20:08:10.2466255Z 14. General Legal Terms
2026-12-16T20:08:10.2466343Z 
2026-12-16T20:08:10.2466872Z 14.1 This License Agreement constitutes the whole legal agreement between you and Google and governs your use of the GDK (excluding any services which Google may provide to you under a separate written agreement), and completely replaces any prior agreements between you and Google in relation to the GDK.
2026-12-16T20:08:10.2467411Z 
2026-12-16T20:08:10.2467965Z 14.2 You agree that if Google does not exercise or enforce any legal right or remedy which is contained in this License Agreement (or which Google has the benefit of under any applicable law), this will not be taken to be a formal waiver of Google's rights and that those rights or remedies will still be available to Google.
2026-12-16T20:08:10.2468523Z 
2026-12-16T20:08:10.2469125Z 14.3 If any court of law, having the jurisdiction to decide on this matter, rules that any provision of this License Agreement is invalid, then that provision will be removed from this License Agreement without affecting the rest of this License Agreement. The remaining provisions of this License Agreement will continue to be valid and enforceable.
2026-12-16T20:08:10.2469729Z 
2026-12-16T20:08:10.2470583Z 14.4 You acknowledge and agree that each member of the group of companies of which Google is the parent shall be third party beneficiaries to this License Agreement and that such other companies shall be entitled to directly enforce, and rely upon, any provision of this License Agreement that confers a benefit on (or rights in favor of) them. Other than this, no other person or company shall be third party beneficiaries to this License Agreement.
2026-12-16T20:08:10.2471348Z 
2026-12-16T20:08:10.2471807Z 14.5 EXPORT RESTRICTIONS. THE GDK IS SUBJECT TO UNITED STATES EXPORT LAWS AND REGULATIONS. YOU MUST COMPLY WITH ALL DOMESTIC AND INTERNATIONAL EXPORT LAWS AND REGULATIONS THAT APPLY TO THE GDK. THESE LAWS INCLUDE RESTRICTIONS ON DESTINATIONS, END USERS AND END USE.
2026-12-16T20:08:10.2472278Z 
2026-12-16T20:08:10.2472872Z 14.6 The rights granted in this License Agreement may not be assigned or transferred by either you or Google without the prior written approval of the other party. Neither you nor Google shall be permitted to delegate their responsibilities or obligations under this License Agreement without the prior written approval of the other party.
2026-12-16T20:08:10.2473472Z 
2026-12-16T20:08:10.2474451Z 14.7 This License Agreement, and your relationship with Google under this License Agreement, shall be governed by the laws of the State of California without regard to its conflict of laws provisions. You and Google agree to submit to the exclusive jurisdiction of the courts located within the county of Santa Clara, California to resolve any legal matter arising from this License Agreement. Notwithstanding this, you agree that Google shall still be allowed to apply for injunctive remedies (or an equivalent type of urgent legal relief) in any jurisdiction.
2026-12-16T20:08:10.2475519Z 
2026-12-16T20:08:10.2475578Z November 19, 2013
2026-12-16T20:08:10.2475721Z ---------------------------------------
2026-12-16T20:08:10.2475882Z Accept? (y/N): 
2026-12-16T20:08:10.2476034Z 6/7: License microxr-sysimage-license:
2026-12-16T20:08:10.2476205Z ---------------------------------------
2026-12-16T20:08:10.2476729Z To get started with the microXR Emulator System Image SDK, you must agree to the following terms and conditions. As described below, please note that this is a preview, emulated version of microXR, subject to change, that you use at your own risk.
2026-12-16T20:08:10.2477172Z 
2026-12-16T20:08:10.2477309Z This is the microXR Emulator System Image SDK License Agreement 1. Introduction
2026-12-16T20:08:10.2477565Z 
2026-12-16T20:08:10.2478324Z 1.1 The microXR Emulator System Image SDK (referred to in the License Agreement as the "SDK" and specifically including the Android system files,, packaged APIs, library files (if and when they are made available), and Google applications and APIs add-ons) is licensed to you subject to the terms of the License Agreement. The License Agreement forms a legally binding contract between you and Google in relation to your use of the SDK.
2026-12-16T20:08:10.2479080Z 
2026-12-16T20:08:10.2479456Z 1.2 "Android" means the Android software stack for devices, as made available under the Android Open Source Project, which is located at the following URL: https://source.android.com/, as updated from time to time.
2026-12-16T20:08:10.2479844Z 
2026-12-16T20:08:10.2480212Z 1.3 "Google" means Google LLC, organized under the laws of the State of Delaware, USA, and operating under the laws of the USA with principal place of business at 1600 Amphitheatre Parkway, Mountain View, CA 94043, USA.
2026-12-16T20:08:10.2480602Z 
2026-12-16T20:08:10.2480605Z 
2026-12-16T20:08:10.2480674Z 2. Accepting this License Agreement
2026-12-16T20:08:10.2480782Z 
2026-12-16T20:08:10.2481010Z 2.1 In order to use the SDK, you must first agree to the License Agreement. You may not use the SDK if you do not accept the License Agreement.
2026-12-16T20:08:10.2481270Z 
2026-12-16T20:08:10.2481445Z 2.2 By clicking to accept and/or using this SDK, you hereby agree to the terms of the License Agreement.
2026-12-16T20:08:10.2481646Z 
2026-12-16T20:08:10.2482078Z 2.3 You may not use the SDK and may not accept the License Agreement if you are a person barred from receiving the SDK under the laws of the United States or other countries, including the country in which you are resident or from which you use the SDK.
2026-12-16T20:08:10.2482525Z 
2026-12-16T20:08:10.2483283Z 2.4 If you are agreeing to be bound by the License Agreement on behalf of your employer or other entity, you represent and warrant that you have full legal authority to bind your employer or such entity to the License Agreement. If you do not have the requisite authority, you may not accept the License Agreement or use the SDK on behalf of your employer or other entity. 3. SDK License from Google
2026-12-16T20:08:10.2483960Z 
2026-12-16T20:08:10.2484388Z 3.1 Subject to the terms of the License Agreement, Google grants you a limited, worldwide, royalty-free, non-assignable, non-exclusive, and non-sublicensable license to use the SDK solely to develop applications for microXR and/or Android XR.
2026-12-16T20:08:10.2484966Z 
2026-12-16T20:08:10.2485347Z 3.2 You may not use this SDK to develop applications for other platforms or to develop another SDK. You are of course free to develop applications for other platforms provided that this SDK is not used for that purpose.
2026-12-16T20:08:10.2485747Z 
2026-12-16T20:08:10.2486433Z 3.3 You agree that Google or third parties own all legal right, title and interest in and to the SDK, including any Intellectual Property Rights that subsist in the SDK. "Intellectual Property Rights" means any and all rights under patent law, copyright law, trade secret law, trademark law, and any and all other proprietary rights. Google reserves all rights not expressly granted to you.
2026-12-16T20:08:10.2487124Z 
2026-12-16T20:08:10.2488119Z 3.4 You may not use the SDK for any purpose not expressly permitted by the License Agreement. Except to the extent required by applicable third party licenses, you may not (a) copy (except for backup purposes), modify, adapt, redistribute, decompile, reverse engineer, disassemble, or create derivative works of the SDK or any part of the SDK; or (b) load any part of the SDK onto a mobile handset or any other hardware device except a personal computer, combine any part of the SDK with other software, or distribute any software or device incorporating a part of the SDK.
2026-12-16T20:08:10.2489087Z 
2026-12-16T20:08:10.2489824Z 3.5 Use, reproduction and distribution of components of the SDK licensed under an open source software license are governed solely by the terms of that open source software license and not the License Agreement. You agree to remain a licensee in good standing in regard to such open source software licenses under all the rights granted and to refrain from any actions that may terminate, suspend, or breach such rights.
2026-12-16T20:08:10.2490625Z 
2026-12-16T20:08:10.2491345Z 3.6 You agree that the form and nature of the SDK that Google provides may change without prior notice to you and that future versions of the SDK may be incompatible with applications developed on previous versions of the SDK. You agree that Google may stop (permanently or temporarily) providing the SDK (or any features within the SDK) to you or to users generally at Google's sole discretion, without prior notice to you.
2026-12-16T20:08:10.2492062Z 
2026-12-16T20:08:10.2492359Z 3.7 Nothing in the License Agreement gives you a right to use any of Google's trade names, trademarks, service marks, logos, domain names, or other distinctive brand features.
2026-12-16T20:08:10.2492683Z 
2026-12-16T20:08:10.2492995Z 3.8 You agree that you will not remove, obscure, or alter any proprietary rights notices (including copyright and trademark notices) that may be affixed to or contained within the SDK.
2026-12-16T20:08:10.2493337Z 
2026-12-16T20:08:10.2493401Z 4. Use of the SDK by You
2026-12-16T20:08:10.2493492Z 
2026-12-16T20:08:10.2493942Z 4.1 Google agrees that it obtains no right, title or interest from you (or your licensors) under the License Agreement in or to any software applications that you develop using the SDK, including any intellectual property rights that subsist in those applications.
2026-12-16T20:08:10.2494409Z 
2026-12-16T20:08:10.2495259Z 4.2 You agree to use the SDK and write applications only for purposes that are permitted by (a) the License Agreement and (b) any applicable law, regulation or generally accepted practices or guidelines in the relevant jurisdictions (including any laws regarding the export of data or software to and from the United States or other relevant countries).
2026-12-16T20:08:10.2495873Z 
2026-12-16T20:08:10.2497237Z 4.3 You agree that if you use the SDK to develop applications for general public users, you will protect the privacy and legal rights of those users. If the users provide you with user names, passwords, or other login information or personal information, you must make the users aware that the information will be available to your application, and you must provide legally adequate privacy notice and protection for those users. If your application stores personal or sensitive information provided by users, it must do so securely. If the user provides your application with Google Account information, your application may only use that information to access the user's Google Account when, and for the limited purposes for which, the user has given you permission to do so.
2026-12-16T20:08:10.2498549Z 
2026-12-16T20:08:10.2499162Z 4.4 You agree that you will not engage in any activity with the SDK, including the development or distribution of an application, that interferes with, disrupts, damages, or accesses in an unauthorized manner the servers, networks, or other properties or services of any third party including, but not limited to, Google or any mobile communications carrier.
2026-12-16T20:08:10.2499780Z 
2026-12-16T20:08:10.2500378Z 4.5 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any data, content, or resources that you create, transmit or display through Android and/or applications for Android, and for the consequences of your actions (including any loss or damage which Google may suffer) by doing so.
2026-12-16T20:08:10.2500976Z 
2026-12-16T20:08:10.2501657Z 4.6 You agree that you are solely responsible for (and that Google has no responsibility to you or to any third party for) any breach of your obligations under the License Agreement, any applicable third party contract or Terms of Service, or any applicable law or regulation, and for the consequences (including any loss or damage which Google or any third party may suffer) of any such breach.
2026-12-16T20:08:10.2502453Z 
2026-12-16T20:08:10.2502961Z 4.7 The SDK is in development, and your testing and feedback are an important part of the development process. By using the SDK, you acknowledge that implementation of some features are still under development and that you should not rely on the SDK having the full functionality of a stable release.
2026-12-16T20:08:10.2503501Z 
2026-12-16T20:08:10.2503630Z 5. Your Developer Credentials
2026-12-16T20:08:10.2503756Z 
2026-12-16T20:08:10.2504299Z 5.1 You agree that you are responsible for maintaining the confidentiality of any developer credentials that may be issued to you by Google or which you may choose yourself and that you will be solely responsible for all applications that are developed under your developer credentials. 6. Privacy and Information
2026-12-16T20:08:10.2505036Z 
2026-12-16T20:08:10.2505877Z 6.1 In order to continually innovate and improve the SDK, Google may collect certain usage statistics from the software including but not limited to a unique identifier, associated IP address, version number of the software, and information on which tools and/or services in the SDK are being used and how they are being used. Before any of this information is collected, the SDK will notify you and seek your consent. If you withhold consent, the information will not be collected.
2026-12-16T20:08:10.2506692Z 
2026-12-16T20:08:10.2507053Z 6.2 The data collected is examined in the aggregate to improve the SDK and is maintained in accordance with Google's Privacy Policy, which is located at the following URL: https://policies.google.com/privacy
2026-12-16T20:08:10.2507434Z 
2026-12-16T20:08:10.2507658Z 6.3 Anonymized and aggregated sets of the data may be shared with Google partners to improve the SDK. 7. Third Party Applications
2026-12-16T20:08:10.2507994Z 
2026-12-16T20:08:10.2509011Z 7.1 If you use the SDK to run applications developed by a third party or that access data, content or resources provided by a third party, you agree that Google is not responsible for those applications, data, content, or resources. You understand that all data, content or resources which you may access through such third party applications are the sole responsibility of the person from which they originated and that Google is not liable for any loss or damage that you may experience as a result of the use or access of any of those third party applications, data, content, or resources.
2026-12-16T20:08:10.2510001Z 
2026-12-16T20:08:10.2510840Z 7.2 You should be aware that the data, content, and resources presented to you through such a third party application may be protected by intellectual property rights which are owned by the providers (or by other persons or companies on their behalf). You may not modify, rent, lease, loan, sell, distribute or create derivative works based on these data, content, or resources (either in whole or in part) unless you have been specifically given permission to do so by the relevant owners.
2026-12-16T20:08:10.2511667Z 
2026-12-16T20:08:10.2512173Z 7.3 You acknowledge that your use of such third party applications, data, content, or resources may be subject to separate terms between you and the relevant third party. In that case, the License Agreement does not affect your legal relationship with these third parties. 8. Using Android APIs
2026-12-16T20:08:10.2512690Z 
2026-12-16T20:08:10.2512746Z 8.1 Google Data APIs
2026-12-16T20:08:10.2512831Z 
2026-12-16T20:08:10.2513687Z 8.1.1 If you use any API to retrieve data from Google, you acknowledge that the data may be protected by intellectual property rights which are owned by Google or those parties that provide the data (or by other persons or companies on their behalf). Your use of any such API may be subject to additional Terms of Service. You may not modify, rent, lease, loan, sell, distribute or create derivative works based on this data (either in whole or in part) unless allowed by the relevant Terms of Service.
2026-12-16T20:08:10.2514616Z 
2026-12-16T20:08:10.2516532Z 8.1.2 If you use any API to retrieve a user's data from Google, you acknowledge and agree that you shall retrieve data only with the user's explicit consent and only when, and for the limited purposes for which, the user has given you permission to do so. If you use the Android Recognition Service API, documented at the following URL: https://developer.android.com/reference/android/speech/RecognitionService, as updated from time to time, you acknowledge that the use of the API is subject to the Data Processing Addendum for Products where Google is a Data Processor, which is located at the following URL: https://privacy.google.com/businesses/gdprprocessorterms/, as updated from time to time. By clicking to accept, you hereby agree to the terms of the Data Processing Addendum for Products where Google is a Data Processor.
2026-12-16T20:08:10.2517944Z 
2026-12-16T20:08:10.2518019Z 9. Terminating this License Agreement
2026-12-16T20:08:10.2518129Z 
2026-12-16T20:08:10.2518316Z 9.1 The License Agreement will continue to apply until terminated by either you or Google as set out below.
2026-12-16T20:08:10.2518537Z 
2026-12-16T20:08:10.2518755Z 9.2 If you want to terminate the License Agreement, you may do so by ceasing your use of the SDK and any relevant developer credentials.
2026-12-16T20:08:10.2519010Z 
2026-12-16T20:08:10.2520204Z 9.3 Google may at any time, terminate the License Agreement with you if: (A) you have breached any provision of the License Agreement; or (B) Google is required to do so by law; or (C) the partner with whom Google offered certain parts of SDK (such as APIs) to you has terminated its relationship with Google or ceased to offer certain parts of the SDK to you; or (D) Google decides to no longer provide the SDK or certain parts of the SDK to users in the country in which you are resident or from which you use the service, or the provision of the SDK or certain SDK services to you by Google is, in Google's sole discretion, no longer commercially viable.
2026-12-16T20:08:10.2521270Z 
2026-12-16T20:08:10.2522038Z 9.4 When the License Agreement comes to an end, all of the legal rights, obligations and liabilities that you and Google have benefited from, been subject to (or which have accrued over time whilst the License Agreement has been in force) or which are expressed to continue indefinitely, shall be unaffected by this cessation, and the provisions of paragraph 14.7 shall continue to apply to such rights, obligations and liabilities indefinitely.
2026-12-16T20:08:10.2522790Z 
2026-12-16T20:08:10.2522861Z 10. DISCLAIMER OF WARRANTIES
2026-12-16T20:08:10.2522959Z 
2026-12-16T20:08:10.2523258Z 10.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT YOUR USE OF THE SDK IS AT YOUR SOLE RISK AND THAT THE SDK IS PROVIDED "AS IS" AND "AS AVAILABLE" WITHOUT WARRANTY OF ANY KIND FROM GOOGLE.
2026-12-16T20:08:10.2523587Z 
2026-12-16T20:08:10.2524040Z 10.2 YOUR USE OF THE SDK AND ANY MATERIAL DOWNLOADED OR OTHERWISE OBTAINED THROUGH THE USE OF THE SDK IS AT YOUR OWN DISCRETION AND RISK AND YOU ARE SOLELY RESPONSIBLE FOR ANY DAMAGE TO YOUR COMPUTER SYSTEM OR OTHER DEVICE OR LOSS OF DATA THAT RESULTS FROM SUCH USE.
2026-12-16T20:08:10.2524513Z 
2026-12-16T20:08:10.2525097Z 10.3 GOOGLE FURTHER EXPRESSLY DISCLAIMS ALL WARRANTIES AND CONDITIONS OF ANY KIND, WHETHER EXPRESS OR IMPLIED, INCLUDING, BUT NOT LIMITED TO THE IMPLIED WARRANTIES AND CONDITIONS OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NON-INFRINGEMENT. 11. LIMITATION OF LIABILITY
2026-12-16T20:08:10.2525601Z 
2026-12-16T20:08:10.2526366Z 11.1 YOU EXPRESSLY UNDERSTAND AND AGREE THAT GOOGLE, ITS SUBSIDIARIES AND AFFILIATES, AND ITS LICENSORS SHALL NOT BE LIABLE TO YOU UNDER ANY THEORY OF LIABILITY FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, CONSEQUENTIAL OR EXEMPLARY DAMAGES THAT MAY BE INCURRED BY YOU, INCLUDING ANY LOSS OF DATA, WHETHER OR NOT GOOGLE OR ITS REPRESENTATIVES HAVE BEEN ADVISED OF OR SHOULD HAVE BEEN AWARE OF THE POSSIBILITY OF ANY SUCH LOSSES ARISING.
2026-12-16T20:08:10.2527276Z 
2026-12-16T20:08:10.2527334Z 12. Indemnification
2026-12-16T20:08:10.2527409Z 
2026-12-16T20:08:10.2528673Z 12.1 To the maximum extent permitted by law, you agree to defend, indemnify and hold harmless Google, its affiliates and their respective directors, officers, employees and agents from and against any and all claims, actions, suits or proceedings, as well as any and all losses, liabilities, damages, costs and expenses (including reasonable attorneys fees) arising out of or accruing from (a) your use of the SDK, (b) any application you develop on the SDK that infringes any copyright, trademark, trade secret, trade dress, patent or other intellectual property right of any person or defames any person or violates their rights of publicity or privacy, and (c) any non-compliance by you with the License Agreement.
2026-12-16T20:08:10.2529896Z 
2026-12-16T20:08:10.2529968Z 13. Changes to the License Agreement
2026-12-16T20:08:10.2530080Z 
2026-12-16T20:08:10.2530489Z 13.1 Google may make changes to the License Agreement as it distributes new versions of the SDK. When these changes are made, Google will make a new version of the License Agreement available on the website where the SDK is made available.
2026-12-16T20:08:10.2530917Z 
2026-12-16T20:08:10.2531001Z 14. General Legal Terms
2026-12-16T20:08:10.2531089Z 
2026-12-16T20:08:10.2531638Z 14.1 The License Agreement constitutes the whole legal agreement between you and Google and governs your use of the SDK (excluding any services which Google may provide to you under a separate written agreement), and completely replaces any prior agreements between you and Google in relation to the SDK.
2026-12-16T20:08:10.2532178Z 
2026-12-16T20:08:10.2532806Z 14.2 You agree that if Google does not exercise or enforce any legal right or remedy which is contained in the License Agreement (or which Google has the benefit of under any applicable law), this will not be taken to be a formal waiver of Google's rights and that those rights or remedies will still be available to Google.
2026-12-16T20:08:10.2533365Z 
2026-12-16T20:08:10.2533956Z 14.3 If any court of law, having the jurisdiction to decide on this matter, rules that any provision of the License Agreement is invalid, then that provision will be removed from the License Agreement without affecting the rest of the License Agreement. The remaining provisions of the License Agreement will continue to be valid and enforceable.
2026-12-16T20:08:10.2534554Z 
2026-12-16T20:08:10.2535427Z 14.4 You acknowledge and agree that each member of the group of companies of which Google is the parent shall be third party beneficiaries to the License Agreement and that such other companies shall be entitled to directly enforce, and rely upon, any provision of the License Agreement that confers a benefit on (or rights in favor of) them. Other than this, no other person or company shall be third party beneficiaries to the License Agreement.
2026-12-16T20:08:10.2536197Z 
2026-12-16T20:08:10.2536658Z 14.5 EXPORT RESTRICTIONS. THE SDK IS SUBJECT TO UNITED STATES EXPORT LAWS AND REGULATIONS. YOU MUST COMPLY WITH ALL DOMESTIC AND INTERNATIONAL EXPORT LAWS AND REGULATIONS THAT APPLY TO THE SDK. THESE LAWS INCLUDE RESTRICTIONS ON DESTINATIONS, END USERS AND END USE.
2026-12-16T20:08:10.2537129Z 
2026-12-16T20:08:10.2537717Z 14.6 The rights granted in the License Agreement may not be assigned or transferred by either you or Google without the prior written approval of the other party. Neither you nor Google shall be permitted to delegate their responsibilities or obligations under the License Agreement without the prior written approval of the other party.
2026-12-16T20:08:10.2538321Z 
2026-12-16T20:08:10.2539293Z 14.7 The License Agreement, and your relationship with Google under the License Agreement, shall be governed by the laws of the State of California without regard to its conflict of laws provisions. You and Google agree to submit to the exclusive jurisdiction of the courts located within the county of Santa Clara, California to resolve any legal matter arising from the License Agreement. Notwithstanding this, you agree that Google shall still be allowed to apply for injunctive remedies (or an equivalent type of urgent legal relief) in any jurisdiction.
2026-12-16T20:08:10.2540386Z ---------------------------------------
2026-12-16T20:08:10.2540548Z Accept? (y/N): 
2026-12-16T20:08:10.2540703Z 7/7: License mips-android-sysimage-license:
2026-12-16T20:08:10.2540883Z ---------------------------------------
2026-12-16T20:08:10.2542103Z MIPS Technologies, Inc. (“MIPS”) Internal Evaluation License Agreement for MIPS Android™ System Images for Android Software Development Kit (SDK): This Internal Evaluation License Agreement (this "Agreement") is entered into by and between MIPS and you (as an individual developer or a legal entity -- identified below as “Recipient”). MIPS shall make the Evaluation Software available to Recipient as described in accordance with the terms and conditions set forth below.
2026-12-16T20:08:10.2542928Z 
2026-12-16T20:08:10.2543998Z By clicking on the “Accept” button, downloading, installing, or otherwise using the Evaluation Materials (defined below), you agree to be bound by the terms of this Agreement effective as of the date you click “Accept” (the “Effective Date”), and if doing so on behalf of an entity, you represent that you are authorized to bind the entity to the terms and conditions of this Agreement. If you do not agree to be bound by the terms and conditions of this Agreement, do not download, install, or use the Evaluation Materials.
2026-12-16T20:08:10.2544944Z 
2026-12-16T20:08:10.2545056Z 1. DEFINITIONS. These terms shall have the following meanings:
2026-12-16T20:08:10.2545205Z 
2026-12-16T20:08:10.2545539Z 1.1 “MIPS” shall mean MIPS Technologies, Inc., a Delaware corporation having a principal place of business at: 955 East Arques Ave., Sunnyvale, CA 94085
2026-12-16T20:08:10.2545918Z 
2026-12-16T20:08:10.2546248Z 1.2 “Evaluation Software” shall mean MIPS Android™ emulator system images for Android Software Development Kit (SDK), as made available to Recipient.
2026-12-16T20:08:10.2546539Z 
2026-12-16T20:08:10.2547196Z 1.3 “Evaluation Materials" means, collectively, the Evaluation Software (in source and/or object code form) and documentation (including, without limitation, any design documents, specifications, reference manuals, and other related materials) related to the Evaluation Software as made available to Recipient.
2026-12-16T20:08:10.2547753Z 
2026-12-16T20:08:10.2549832Z 1.4 “Open Source Software” means any software that requires (as a condition of use, modification and/or distribution of such software) that such software or other software incorporated into, derived from or distributed with such software (a) be disclosed or distributed in source code form; or (b) be licensed by the user to third parties for the purpose of making and/or distributing derivative works; or (c) be redistributable at no charge. Open Source Software includes, without limitation, software licensed or distributed under any of the following licenses or distribution models, or licenses or distribution models substantially similar to any of the following: (a) GNU’s General Public License (GPL) or Lesser/Library GPL (LGPL), (b) the Artistic License (e.g., PERL), (c) the Mozilla Public License, (d) the Netscape Public License, (e) the Sun Community Source License (SCSL), (f) the Sun Industry Source License (SISL), (g) the Apache Software license and (h) the Common Public License (CPL).
2026-12-16T20:08:10.2551487Z 
2026-12-16T20:08:10.2552108Z 1.5 “Pre-Release Materials” means “alpha” or “beta” designated pre-release features, which may not be fully functional, which MIPS may substantially modify in producing any production version of the Evaluation Materials, and/or which is still under development by MIPS and/or MIPS’ suppliers.
2026-12-16T20:08:10.2552637Z 
2026-12-16T20:08:10.2553658Z 2. PURPOSE. MIPS desires to make the Evaluation Materials available to Recipient solely for Recipient's internal evaluation of the Evaluation Software to evaluate the desirability of cooperating with MIPS in developing products that are compatible with the Evaluation Software and/or to advise MIPS as to possible modifications to the Evaluation Software. Recipient may not disclose, distribute, modify (except to facilitate the above-mentioned internal evaluation), or make commercial use of the Evaluation Materials or any modifications of the Evaluation Materials.
2026-12-16T20:08:10.2554791Z 
2026-12-16T20:08:10.2555549Z THE EVALUATION MATERIALS ARE PROVIDED FOR EVALUATION PURPOSES ONLY AND MAY NOT BE MODIFIED (EXCEPT TO FACILITATE THE INTERNAL EVALUATION) OR DISTRIBUTED BY RECIPIENT OR INCORPORATED INTO RECIPIENT’S PRODUCTS OR SOFTWARE. PLEASE CONTACT A MIPS SALES REPRESENTATIVE TO LEARN ABOUT THE AVAILABILITY AND COST OF A COMMERCIAL VERSION OF THE EVALUATION SOFTWARE.
2026-12-16T20:08:10.2556188Z 
2026-12-16T20:08:10.2556689Z 3. TITLE. Title to the Evaluation Materials remains with MIPS or its suppliers. Recipient shall not mortgage, pledge or encumber the Evaluation Materials in any way. Recipient shall return all Evaluation Materials, keeping no copies, upon termination or expiration of this Agreement.
2026-12-16T20:08:10.2557206Z 
2026-12-16T20:08:10.2559327Z 4. LICENSE. MIPS grants Recipient a royalty-free, personal, nontransferable, nonexclusive license under its copyrights to use the Evaluation Software only for the purposes described in paragraph 2 above and only for a period beginning on the Effective Date and extending to the first anniversary of the Effective Date (the “Evaluation Period”). Unless otherwise communicated in writing by MIPS to Recipient, to the extent the Evaluation Software is provided in more than one delivery or release (each, a “Release”) the license grant in this Section 4 and the Evaluation Period shall apply to each Release, in which case the Evaluation Period shall begin on the date that the Release is made generally available and continue to the first anniversary of such date. Recipient may not make modifications to the Evaluation Software. Recipient shall not disassemble, reverse-engineer, or decompile any software that is not provided to Recipient in source code form.
2026-12-16T20:08:10.2560986Z 
2026-12-16T20:08:10.2560989Z 
2026-12-16T20:08:10.2561582Z EXCEPT AS PROVIDED HEREIN, NO OTHER LICENSE, EXPRESS OR IMPLIED, BY ESTOPPEL OR OTHERWISE, TO ANY OTHER MIPS INTELLECTUAL PROPERTY RIGHTS IS GRANTED TO THE RECIPIENT. OTHER THAN AS EXPLICITLY SET FORTH IN PARAGRAPH 2 ABOVE, NO RIGHT TO COPY, TO REPRODUCE, TO MODIFY, OR TO CREATE DERIVATIVE WORKS OF, THE EVALUATION MATERIALS IS GRANTED HEREIN.
2026-12-16T20:08:10.2562177Z 
2026-12-16T20:08:10.2562634Z 5. NO OBLIGATION. Recipient shall have no duty to purchase or license any product from MIPS. MIPS and its suppliers shall have no obligation to provide support for, or develop a non-evaluation version of, the Evaluation Software or to license any version of it.
2026-12-16T20:08:10.2563224Z 
2026-12-16T20:08:10.2565392Z 6. MODIFICATIONS. This Agreement does not obligate Recipient to provide MIPS with comments or suggestions regarding Evaluation Materials. However, should Recipient provide MIPS with comments or suggestions for the modification, correction, improvement or enhancement of (a) the Evaluation Materials or (b) MIPS products or processes which may embody the Evaluation Materials, then Recipient agrees to grant and hereby grants to MIPS a non-exclusive, irrevocable, worldwide, fully paid-up, royalty-free license, with the right to sublicense MIPS’ licensees and customers, under Recipient’s Intellectual property rights, to use and disclose such comments and suggestions in any manner MIPS chooses and to display, perform, copy, make, have made, use, sell, offer to sell, import, and otherwise dispose of MIPS’ and its sublicensee’s products embodying such comments and suggestions in any manner and via any media MIPS chooses, without reference to the source.
2026-12-16T20:08:10.2567030Z 
2026-12-16T20:08:10.2568045Z 7. WARRANTY DISCLAIMER. MIPS AND ITS SUPPLIERS MAKE NO WARRANTIES WITH RESPECT TO EVALUATION MATERIALS, EITHER EXPRESS OR IMPLIED, INCLUDING ANY IMPLIED WARRANTIES OF MERCHANTABILITY OR FITNESS FOR A PARTICULAR PURPOSE, OR ANY IMPLIED WARRANTY OF NONINFRINGEMENT WITH RESPECT TO THIRD PARTY INTELLECTUAL PROPERTY. RECIPIENT ACKNOWLEDGES AND AGREES THAT THE EVALUATION MATERIALS ARE PROVIDED “AS IS,” WITHOUT WARRANTY OF ANY KIND.
2026-12-16T20:08:10.2568827Z 
2026-12-16T20:08:10.2569846Z 8. LIMITATION OF LIABILITY. MIPS AND ITS SUPPLIERS SHALL NOT BE LIABLE FOR ANY PROPERTY DAMAGE, PERSONAL INJURY, LOSS OF PROFITS, INTERRUPTION OF BUSINESS OR FOR ANY DIRECT, INDIRECT, SPECIAL, CONSEQUENTIAL OR INCIDENTAL DAMAGES, HOWEVER CAUSED OR ALLEGED, WHETHER FOR BREACH OF WARRANTY, CONTRACT, STRICT LIABILITY OR OTHERWISE, INCLUDING WITHOUT LIMITATION, UNDER TORT OR OTHER LEGAL THEORY. MIPS AND ITS SUPPLIERS DISCLAIM ANY AND ALL LIABILITY, INCLUDING LIABILITY FOR INFRINGEMENT OF ANY INTELLECTUAL PROPERTY RIGHTS OF ANY KIND RELATING TO THE EVALUATION MATERIALS.
2026-12-16T20:08:10.2570855Z 
2026-12-16T20:08:10.2571253Z 9. EXPIRATION. MIPS may terminate this Agreement immediately after a breach by Recipient or otherwise at MIPS’ reasonable discretion and upon five (5) business days’ notice to Recipient.
2026-12-16T20:08:10.2571605Z 
2026-12-16T20:08:10.2571663Z 10. GENERAL.
2026-12-16T20:08:10.2571731Z 
2026-12-16T20:08:10.2573583Z 10.1 Controlling Law. This Agreement shall be governed by California law excluding its choice of law rules. With the exception of MIPS’ rights to enforce its intellectual property rights and any confidentiality obligations under this Agreement or any licenses distributed with the Evaluation Materials, all disputes and any claims arising under or relating to this Agreement shall be subject to the exclusive jurisdiction and venue of the state and federal courts located in Santa Clara County, California. Each party hereby agrees to jurisdiction and venue in the courts set forth in the preceding sentence. The parties agree that the United Nations Convention on Contracts for the International Sale of Goods is specifically excluded from application to this Agreement. The parties consent to the personal jurisdiction of the above courts.
2026-12-16T20:08:10.2575102Z 
2026-12-16T20:08:10.2575979Z 10.2 Remedies. Recipient acknowledges and agrees that any breach of confidentiality obligations under this Agreement or any licenses distributed with the Evaluation Materials, as well as any disclosure, commercialization, or public use of the Evaluation Materials, would cause irreparable injury to MIPS, and therefore Recipient agrees to consent to, and hereby consents to, the grant of an injunction by any court of competent jurisdiction in the event of an actual or threatened breach.
2026-12-16T20:08:10.2576838Z 
2026-12-16T20:08:10.2577939Z 10.3 Assignment. Recipient may not delegate, assign or transfer this Agreement, the license granted or any of Recipient’s rights, obligations, or duties hereunder, expressly, by implication, by operation of law, by way of merger (regardless of whether Recipient is the surviving entity) or acquisition, or otherwise and any attempt to do so, without MIPS’ express prior written consent, shall be ineffective, null and void. MIPS may freely assign this Agreement, and its rights and obligations hereunder, in its sole discretion.
2026-12-16T20:08:10.2578846Z 
2026-12-16T20:08:10.2579665Z 10.4 Entire Agreement. This Agreement constitutes the entire agreement between Recipient and MIPS and supersedes in their entirety any and all oral or written agreements previously existing between Recipient and MIPS with respect to the subject matter hereof. This Agreement may only be amended or supplemented by a writing that refers explicitly to this Agreement and that is signed or otherwise accepted by duly authorized representatives of Recipient and MIPS.
2026-12-16T20:08:10.2580470Z 
2026-12-16T20:08:10.2581280Z 10.5 Severability. In the event that any provision of this Agreement is finally adjudicated to be unenforceable or invalid under any applicable law, such unenforceability or invalidity shall not render this Agreement unenforceable or invalid as a whole, and, in such event, such unenforceable or invalid provision shall be interpreted so as to best accomplish the objectives of such provision within the limits of applicable law or applicable court decisions.
2026-12-16T20:08:10.2582175Z 
2026-12-16T20:08:10.2584768Z 10.6 Export Regulations / Export Control. Recipient shall not export, either directly or indirectly, any product, service or technical data or system incorporating the Evaluation Materials without first obtaining any required license or other necessary approval from the U.S. Department of Commerce or any other governing agency or department of the United States Government. In the event any product is exported from the United States or re-exported from a foreign destination by Recipient, Recipient shall ensure that the distribution and export/re-export or import of the product is in compliance with all applicable laws, regulations, orders, or other restrictions of the U.S. Export Administration Regulations and the appropriate foreign government. Recipient agrees that neither it nor any of its subsidiaries will export/re-export any technical data, process, product, or service, directly or indirectly, to any country for which the United States government or any agency thereof or the foreign government from where it is shipping requires an export license, or other governmental approval, without first obtaining such license or approval. Recipient also agrees to implement measures to ensure that foreign national employees are authorized to receive any information controlled by U.S. export control laws. An export is "deemed" to take place when information is released to a foreign national wherever located.
2026-12-16T20:08:10.2587339Z 
2026-12-16T20:08:10.2589449Z 10.7 Special Terms for Pre-Release Materials. If so indicated in the description of the Evaluation Software, the Evaluation Software may contain Pre-Release Materials. Recipient hereby understands, acknowledges and agrees that: (i) Pre-Release Materials may not be fully tested and may contain bugs or errors; (ii) Pre-Release materials are not suitable for commercial release in their current state; (iii) regulatory approvals for Pre-Release Materials (such as UL or FCC) have not been obtained, and Pre-Release Materials may therefore not be certified for use in certain countries or environments or may not be suitable for certain applications and (iv) MIPS can provide no assurance that it will ever produce or make generally available a production version of the Pre-Release Materials . MIPS is not under any obligation to develop and/or release or offer for sale or license a final product based upon the Pre-Release Materials and may unilaterally elect to abandon the Pre-Release Materials or any such development platform at any time and without any obligation or liability whatsoever to Recipient or any other person.
2026-12-16T20:08:10.2591478Z 
2026-12-16T20:08:10.2591852Z ANY PRE-RELEASE MATERIALS ARE NON-QUALIFIED AND, AS SUCH, ARE PROVIDED “AS IS” AND “AS AVAILABLE”, POSSIBLY WITH FAULTS, AND WITHOUT REPRESENTATION OR WARRANTY OF ANY KIND.
2026-12-16T20:08:10.2592173Z 
2026-12-16T20:08:10.2593301Z 10.8 Open Source Software. In the event Open Source software is included with Evaluation Software, such Open Source software is licensed pursuant to the applicable Open Source software license agreement identified in the Open Source software comments in the applicable source code file(s) and/or file header as indicated in the Evaluation Software. Additional detail may be available (where applicable) in the accompanying on-line documentation. With respect to the Open Source software, nothing in this Agreement limits any rights under, or grants rights that supersede, the terms of any applicable Open Source software license agreement.
2026-12-16T20:08:10.2594470Z ---------------------------------------
2026-12-16T20:08:10.2594660Z Accept? (y/N): All SDK package licenses accepted
2026-12-16T20:08:10.2594937Z 
2026-12-16T20:08:10.2972479Z [command]/usr/local/lib/android/sdk/cmdline-tools/22.0/bin/sdkmanager platform-tools
2026-12-16T20:08:10.4052701Z WARNING: The SDK Manager CLI tool (sdkmanager) is deprecated. Use Android CLI instead.
2026-12-16T20:08:10.4061189Z The 'android' binary can also be found in the cmdline-tools directory, and 'android sdk' is the replacement for 'sdkmanager'.
2026-12-16T20:08:10.4061947Z To learn more about the Android CLI and how to use it, see the documentation (https://d.android.com/tools/agents/android-cli)
2026-12-16T20:08:10.4062326Z 
2026-12-16T20:08:10.9033035Z Loading package information...                                                  
2026-12-16T20:08:10.9544233Z Loading local repository...                                                     
2026-12-16T20:08:10.9544649Z [                                       ] 3% Loading local repository...        
2026-12-16T20:08:10.9610845Z [                                       ] 3% Fetch remote repository...         
2026-12-16T20:08:11.1389491Z [=                                      ] 3% Fetch remote repository...         
2026-12-16T20:08:11.1790003Z [=                                      ] 4% Fetch remote repository...         
2026-12-16T20:08:11.2015965Z [=                                      ] 5% Fetch remote repository...         
2026-12-16T20:08:11.2345949Z [==                                     ] 5% Fetch remote repository...         
2026-12-16T20:08:11.2871358Z [==                                     ] 6% Fetch remote repository...         
2026-12-16T20:08:11.3315257Z [==                                     ] 7% Fetch remote repository...         
2026-12-16T20:08:11.3345598Z [==                                     ] 7% Computing updates...               
2026-12-16T20:08:11.3396127Z [===                                    ] 8% Computing updates...               
2026-12-16T20:08:11.3446486Z [===                                    ] 10% Computing updates...              
2026-12-16T20:08:11.3447225Z [=======================================] 100% Computing updates...             
2026-12-16T20:08:11.3447593Z 
2026-12-16T20:08:11.3912213Z ##[group]Run set -euo pipefail
2026-12-16T20:08:11.3912426Z set -euo pipefail
2026-12-16T20:08:11.3912769Z sdkmanager "platform-tools" "build-tools;${ANDROID_BUILD_TOOLS_VERSION}" "platforms;android-${ANDROID_PLATFORM_VERSION}" "ndk;${NDK_VERSION}"
2026-12-16T20:08:11.3913200Z echo "ANDROID_NDK_HOME=$ANDROID_SDK_ROOT/ndk/${NDK_VERSION}" >> "$GITHUB_ENV"
2026-12-16T20:08:11.3913445Z cargo install cargo-ndk --locked
2026-12-16T20:08:11.3913613Z cargo ndk --version
2026-12-16T20:08:11.3940834Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:08:11.3941031Z env:
2026-12-16T20:08:11.3941154Z   GODOT_VERSION: 4.8
2026-12-16T20:08:11.3941298Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:08:11.3941462Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:08:11.3941620Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:08:11.3949568Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:08:11.3949771Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:08:11.3949915Z   OUT_DIR: out
2026-12-16T20:08:11.3950037Z   CARGO_INCREMENTAL: 0
2026-12-16T20:08:11.3950171Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:08:11.3950321Z   CARGO_TERM_COLOR: always
2026-12-16T20:08:11.3950456Z   RUST_BACKTRACE: short
2026-12-16T20:08:11.3950588Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:08:11.3950740Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:08:11.3950910Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:08:11.3951074Z   CACHE_ON_FAILURE: true
2026-12-16T20:08:11.3951271Z   JAVA_HOME: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:08:11.3951540Z   JAVA_HOME_17_X64: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:08:11.3951762Z   ANDROID_HOME: /usr/local/lib/android/sdk
2026-12-16T20:08:11.3951935Z   ANDROID_SDK_ROOT: /usr/local/lib/android/sdk
2026-12-16T20:08:11.3952264Z ##[endgroup]
2026-12-16T20:08:11.4857748Z WARNING: The SDK Manager CLI tool (sdkmanager) is deprecated. Use Android CLI instead.
2026-12-16T20:08:11.4870344Z The 'android' binary can also be found in the cmdline-tools directory, and 'android sdk' is the replacement for 'sdkmanager'.
2026-12-16T20:08:11.4875750Z To learn more about the Android CLI and how to use it, see the documentation (https://d.android.com/tools/agents/android-cli)
2026-12-16T20:08:11.4876317Z 
2026-12-16T20:08:11.9692397Z Loading package information...                                                  
2026-12-16T20:08:12.0298113Z Loading local repository...                                                     
2026-12-16T20:08:12.0298660Z [                                       ] 3% Loading local repository...        
2026-12-16T20:08:12.0365307Z [                                       ] 3% Fetch remote repository...         
2026-12-16T20:08:12.2186867Z [=                                      ] 3% Fetch remote repository...         
2026-12-16T20:08:12.2876786Z [=                                      ] 4% Fetch remote repository...         
2026-12-16T20:08:12.3085987Z [=                                      ] 5% Fetch remote repository...         
2026-12-16T20:08:12.3356324Z [==                                     ] 5% Fetch remote repository...         
2026-12-16T20:08:12.3793519Z [==                                     ] 6% Fetch remote repository...         
2026-12-16T20:08:12.4152596Z [==                                     ] 7% Fetch remote repository...         
2026-12-16T20:08:12.4195688Z [==                                     ] 7% Computing updates...               
2026-12-16T20:08:12.4219971Z [===                                    ] 8% Computing updates...               
2026-12-16T20:08:12.4308176Z [===                                    ] 10% Computing updates...              
2026-12-16T20:08:12.9297428Z [===                                    ] 10% Installing NDK (Side by side) 27.2
2026-12-16T20:08:13.4790980Z [===                                    ] 10% Downloading android-ndk-r27c-linux
2026-12-16T20:08:14.0560611Z [====                                   ] 10% Downloading android-ndk-r27c-linux
2026-12-16T20:08:15.0731389Z [====                                   ] 11% Downloading android-ndk-r27c-linux
2026-12-16T20:08:15.6868486Z [====                                   ] 12% Downloading android-ndk-r27c-linux
2026-12-16T20:08:16.1320289Z [=====                                  ] 13% Downloading android-ndk-r27c-linux
2026-12-16T20:08:16.5512641Z [=====                                  ] 14% Downloading android-ndk-r27c-linux
2026-12-16T20:08:16.8614960Z [=====                                  ] 15% Downloading android-ndk-r27c-linux
2026-12-16T20:08:17.0731415Z [======                                 ] 15% Downloading android-ndk-r27c-linux
2026-12-16T20:08:17.4598805Z [======                                 ] 16% Downloading android-ndk-r27c-linux
2026-12-16T20:08:18.0232157Z [======                                 ] 17% Downloading android-ndk-r27c-linux
2026-12-16T20:08:18.4240880Z [=======                                ] 18% Downloading android-ndk-r27c-linux
2026-12-16T20:08:18.9653369Z [=======                                ] 19% Downloading android-ndk-r27c-linux
2026-12-16T20:08:19.1669391Z [=======                                ] 20% Downloading android-ndk-r27c-linux
2026-12-16T20:08:19.3496684Z [========                               ] 20% Downloading android-ndk-r27c-linux
2026-12-16T20:08:20.0503805Z [========                               ] 21% Downloading android-ndk-r27c-linux
2026-12-16T20:08:20.4460801Z [========                               ] 22% Downloading android-ndk-r27c-linux
2026-12-16T20:08:20.8910246Z [=========                              ] 23% Downloading android-ndk-r27c-linux
2026-12-16T20:08:21.4190018Z [=========                              ] 24% Downloading android-ndk-r27c-linux
2026-12-16T20:08:21.6213795Z [=========                              ] 25% Downloading android-ndk-r27c-linux
2026-12-16T20:08:21.8161491Z [==========                             ] 25% Downloading android-ndk-r27c-linux
2026-12-16T20:08:22.3503942Z [==========                             ] 26% Downloading android-ndk-r27c-linux
2026-12-16T20:08:22.7454188Z [==========                             ] 27% Downloading android-ndk-r27c-linux
2026-12-16T20:08:23.3245512Z [===========                            ] 28% Downloading android-ndk-r27c-linux
2026-12-16T20:08:23.7509735Z [===========                            ] 29% Downloading android-ndk-r27c-linux
2026-12-16T20:08:23.9373768Z [===========                            ] 30% Downloading android-ndk-r27c-linux
2026-12-16T20:08:24.2756743Z [============                           ] 30% Downloading android-ndk-r27c-linux
2026-12-16T20:08:24.6818388Z [============                           ] 31% Downloading android-ndk-r27c-linux
2026-12-16T20:08:25.1500340Z [============                           ] 32% Downloading android-ndk-r27c-linux
2026-12-16T20:08:25.1507692Z [============                           ] 33% Downloading android-ndk-r27c-linux
2026-12-16T20:08:25.4076941Z [============                           ] 33% Unzipping...                      
2026-12-16T20:08:25.4118959Z [============                           ] 33% Unzipping... android-ndk-r27c/    
2026-12-16T20:08:25.4156408Z [============                           ] 33% Unzipping... android-ndk-r27c/READ
2026-12-16T20:08:25.4199312Z [=============                          ] 33% Unzipping... android-ndk-r27c/READ
2026-12-16T20:08:25.4205647Z [=============                          ] 33% Unzipping... android-ndk-r27c/meta
2026-12-16T20:08:25.5191849Z [=============                          ] 33% Unzipping... android-ndk-r27c/shad
2026-12-16T20:08:25.5212703Z [=============                          ] 33% Unzipping... android-ndk-r27c/ndk-
2026-12-16T20:08:25.5213432Z [=============                          ] 33% Unzipping... android-ndk-r27c/wrap
2026-12-16T20:08:25.5214133Z [=============                          ] 33% Unzipping... android-ndk-r27c/ndk-
2026-12-16T20:08:25.7981852Z [=============                          ] 33% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:26.8373131Z [=============                          ] 34% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:27.0240231Z [=============                          ] 35% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:27.1226508Z [==============                         ] 35% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:28.8053259Z [==============                         ] 36% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:29.3238591Z [==============                         ] 37% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:29.9352172Z [===============                        ] 38% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:30.4995702Z [===============                        ] 39% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:30.7925695Z [===============                        ] 40% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:31.1630150Z [================                       ] 40% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:31.7614019Z [================                       ] 41% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:32.2667691Z [================                       ] 42% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:33.1384503Z [=================                      ] 43% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:33.7887365Z [=================                      ] 44% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:34.2920819Z [=================                      ] 45% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:34.4402312Z [==================                     ] 45% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:34.9641723Z [==================                     ] 46% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:35.6230638Z [==================                     ] 47% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:36.1628687Z [===================                    ] 48% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:36.6756449Z [===================                    ] 49% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:36.8261487Z [===================                    ] 50% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:36.9841444Z [====================                   ] 50% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:38.0122347Z [====================                   ] 51% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:38.4203168Z [====================                   ] 52% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:39.1254076Z [=====================                  ] 53% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:39.4177734Z [=====================                  ] 54% Unzipping... android-ndk-r27c/tool
2026-12-16T20:08:39.4901893Z [=====================                  ] 54% Unzipping... android-ndk-r27c/buil
2026-12-16T20:08:39.7281263Z [=====================                  ] 54% Unzipping... android-ndk-r27c/sour
2026-12-16T20:08:39.7296644Z [=====================                  ] 54% Unzipping... android-ndk-r27c/NOTI
2026-12-16T20:08:39.7297141Z [=====================                  ] 54% Unzipping... android-ndk-r27c/ndk-
2026-12-16T20:08:39.7306952Z [=====================                  ] 54% Unzipping... android-ndk-r27c/NOTI
2026-12-16T20:08:39.7325899Z [=====================                  ] 54% Unzipping... android-ndk-r27c/pyth
2026-12-16T20:08:39.7625410Z [=====================                  ] 54% Unzipping... android-ndk-r27c/preb
2026-12-16T20:08:39.7626283Z [=====================                  ] 54% Unzipping... android-ndk-r27c/ndk-
2026-12-16T20:08:39.7626841Z [=====================                  ] 54% Unzipping... android-ndk-r27c/sour
2026-12-16T20:08:39.8069509Z [=====================                  ] 54% Unzipping... android-ndk-r27c/simp
2026-12-16T20:08:39.9169059Z [=====================                  ] 55% Unzipping... android-ndk-r27c/simp
2026-12-16T20:08:39.9904925Z [=====================                  ] 55% Unzipping... android-ndk-r27c/CHAN
2026-12-16T20:08:39.9905681Z [=======================================] 100% Unzipping... android-ndk-r27c/CHA
2026-12-16T20:08:40.2590433Z 
2026-12-16T20:08:40.4330622Z     Updating crates.io index
2026-12-16T20:08:40.5700731Z  Downloading crates ...
2026-12-16T20:08:40.7929251Z   Downloaded cargo-ndk v4.1.2
2026-12-16T20:08:40.8946186Z      Ignored package `cargo-ndk v4.1.2` is already installed, use --force to override
2026-12-16T20:08:40.9198056Z cargo-ndk 4.1.2
2026-12-16T20:08:40.9224322Z ##[group]Run set -euo pipefail
2026-12-16T20:08:40.9224522Z set -euo pipefail
2026-12-16T20:08:40.9224673Z test -d "${JAVA_HOME}/bin"
2026-12-16T20:08:40.9225013Z test -x "${ANDROID_SDK_ROOT}/platform-tools/adb"
2026-12-16T20:08:40.9225273Z test -x "${ANDROID_SDK_ROOT}/build-tools/${ANDROID_BUILD_TOOLS_VERSION}/apksigner"
2026-12-16T20:08:40.9225546Z "${ANDROID_SDK_ROOT}/platform-tools/adb" start-server
2026-12-16T20:08:40.9225758Z keystore_dir="$HOME/.local/share/godot/keystores"
2026-12-16T20:08:40.9225959Z mkdir -p "$keystore_dir" "$HOME/.config/godot"
2026-12-16T20:08:40.9226160Z if [ ! -f "$keystore_dir/debug.keystore" ]; then
2026-12-16T20:08:40.9226651Z   "${JAVA_HOME}/bin/keytool" -genkeypair -keystore "$keystore_dir/debug.keystore" -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
2026-12-16T20:08:40.9227131Z fi
2026-12-16T20:08:40.9227250Z printf '%s\n' \
2026-12-16T20:08:40.9227411Z   '[gd_resource type="EditorSettings" format=3]' \
2026-12-16T20:08:40.9227587Z   '' \
2026-12-16T20:08:40.9227702Z   '[resource]' \
2026-12-16T20:08:40.9227896Z   "export/android/debug_keystore = \"${keystore_dir}/debug.keystore\"" \
2026-12-16T20:08:40.9228274Z   'export/android/debug_keystore_pass = "android"' \
2026-12-16T20:08:40.9228484Z   "export/android/java_sdk_path = \"${JAVA_HOME}\"" \
2026-12-16T20:08:40.9228706Z   "export/android/android_sdk_path = \"${ANDROID_SDK_ROOT}\"" \
2026-12-16T20:08:40.9228953Z   'export/android/shutdown_adb_on_exit = false' \
2026-12-16T20:08:40.9229174Z   > "$HOME/.config/godot/editor_settings-${GODOT_VERSION%.*}.tres"
2026-12-16T20:08:40.9229426Z cat "$HOME/.config/godot/editor_settings-${GODOT_VERSION%.*}.tres"
2026-12-16T20:08:40.9256052Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:08:40.9256240Z env:
2026-12-16T20:08:40.9256350Z   GODOT_VERSION: 4.8
2026-12-16T20:08:40.9256489Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:08:40.9256649Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:08:40.9256790Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:08:40.9256941Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:08:40.9257094Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:08:40.9257236Z   OUT_DIR: out
2026-12-16T20:08:40.9257349Z   CARGO_INCREMENTAL: 0
2026-12-16T20:08:40.9257478Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:08:40.9257624Z   CARGO_TERM_COLOR: always
2026-12-16T20:08:40.9257755Z   RUST_BACKTRACE: short
2026-12-16T20:08:40.9257884Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:08:40.9258024Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:08:40.9258192Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:08:40.9258353Z   CACHE_ON_FAILURE: true
2026-12-16T20:08:40.9258541Z   JAVA_HOME: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:08:40.9258808Z   JAVA_HOME_17_X64: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:08:40.9259030Z   ANDROID_HOME: /usr/local/lib/android/sdk
2026-12-16T20:08:40.9259194Z   ANDROID_SDK_ROOT: /usr/local/lib/android/sdk
2026-12-16T20:08:40.9259402Z   ANDROID_NDK_HOME: /usr/local/lib/android/sdk/ndk/27.2.12479018
2026-12-16T20:08:40.9259587Z ##[endgroup]
2026-12-16T20:08:41.1226920Z * daemon not running; starting now at tcp:5037
2026-12-16T20:08:41.2472673Z * daemon started successfully
2026-12-16T20:08:41.6176072Z Generating 2,048 bit RSA key pair and self-signed certificate (SHA256withRSA) with a validity of 10,000 days
2026-12-16T20:08:41.6188214Z 	for: CN=Android Debug, O=Android, C=US
2026-12-16T20:08:41.7566777Z [gd_resource type="EditorSettings" format=3]
2026-12-16T20:08:41.7567018Z 
2026-12-16T20:08:41.7567114Z [resource]
2026-12-16T20:08:41.7567822Z export/android/debug_keystore = "/home/runner/.local/share/godot/keystores/debug.keystore"
2026-12-16T20:08:41.7568298Z export/android/debug_keystore_pass = "android"
2026-12-16T20:08:41.7568803Z export/android/java_sdk_path = "/opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64"
2026-12-16T20:08:41.7569326Z export/android/android_sdk_path = "/usr/local/lib/android/sdk"
2026-12-16T20:08:41.7569726Z export/android/shutdown_adb_on_exit = false
2026-12-16T20:08:41.7604062Z ##[group]Run set -euo pipefail
2026-12-16T20:08:41.7604262Z set -euo pipefail
2026-12-16T20:08:41.7604426Z xvfb-run -a "$HOME/.local/bin/godot" \
2026-12-16T20:08:41.7604647Z   --rendering-driver opengl3 --audio-driver Dummy \
2026-12-16T20:08:41.7605037Z   --import --path "godot/bpm"
2026-12-16T20:08:41.7632038Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:08:41.7632223Z env:
2026-12-16T20:08:41.7632335Z   GODOT_VERSION: 4.8
2026-12-16T20:08:41.7632479Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:08:41.7632638Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:08:41.7632773Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:08:41.7632918Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:08:41.7633080Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:08:41.7633217Z   OUT_DIR: out
2026-12-16T20:08:41.7633338Z   CARGO_INCREMENTAL: 0
2026-12-16T20:08:41.7633618Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:08:41.7633779Z   CARGO_TERM_COLOR: always
2026-12-16T20:08:41.7633913Z   RUST_BACKTRACE: short
2026-12-16T20:08:41.7634041Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:08:41.7634190Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:08:41.7634357Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:08:41.7634519Z   CACHE_ON_FAILURE: true
2026-12-16T20:08:41.7634858Z   JAVA_HOME: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:08:41.7635126Z   JAVA_HOME_17_X64: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:08:41.7635344Z   ANDROID_HOME: /usr/local/lib/android/sdk
2026-12-16T20:08:41.7635518Z   ANDROID_SDK_ROOT: /usr/local/lib/android/sdk
2026-12-16T20:08:41.7635719Z   ANDROID_NDK_HOME: /usr/local/lib/android/sdk/ndk/27.2.12479018
2026-12-16T20:08:41.7635906Z ##[endgroup]
2026-12-16T20:08:42.2238495Z Godot Engine v4.8.stable.official.6b1d9928d - https://godotengine.org
2026-12-16T20:08:43.8288791Z WARNING: Could not set V-Sync mode, as changing V-Sync mode is not supported by the graphics driver.
2026-12-16T20:08:43.8289422Z      at: set_use_vsync (platform/linuxbsd/x11/gl_manager_x11.cpp:372)
2026-12-16T20:08:44.2933623Z OpenGL API 4.5 (Core Profile) Mesa 26.0.8-1ubuntu0.3 - Compatibility - Using Device: Mesa - llvmpipe (LLVM 21.1.8, 256 bits)
2026-12-16T20:08:44.2934032Z 
2026-12-16T20:08:44.9777909Z ERROR: Required Vulkan instance extension VK_KHR_surface not found.
2026-12-16T20:08:44.9778559Z    at: _initialize_instance_extensions (drivers/vulkan/rendering_context_driver_vulkan.cpp:494)
2026-12-16T20:08:44.9779061Z ERROR: Condition "err != OK" is true. Returning: err
2026-12-16T20:08:44.9779485Z    at: initialize (drivers/vulkan/rendering_context_driver_vulkan.cpp:918)
2026-12-16T20:08:49.2824412Z ##[group]Run set -euo pipefail
2026-12-16T20:08:49.2824619Z set -euo pipefail
2026-12-16T20:08:49.2825116Z export GODOT_ANDROID_KEYSTORE_DEBUG_PATH="$HOME/.local/share/godot/keystores/debug.keystore"
2026-12-16T20:08:49.2825593Z export GODOT_ANDROID_KEYSTORE_DEBUG_USER="androiddebugkey"
2026-12-16T20:08:49.2825944Z export GODOT_ANDROID_KEYSTORE_DEBUG_PASSWORD="android"
2026-12-16T20:08:49.2826222Z mkdir -p build
2026-12-16T20:08:49.2826452Z xvfb-run -a "$HOME/.local/bin/godot" \
2026-12-16T20:08:49.2826754Z   --rendering-driver opengl3 --audio-driver Dummy \
2026-12-16T20:08:49.2827061Z   --export-debug Android "build/${MATRIX_APK_NAME}"
2026-12-16T20:08:49.2827303Z test -s "build/${MATRIX_APK_NAME}"
2026-12-16T20:08:49.2827471Z ls -lh "build/${MATRIX_APK_NAME}"
2026-12-16T20:08:49.2827616Z 
2026-12-16T20:08:49.2827738Z # Build Linux export (debug)
2026-12-16T20:08:49.2827920Z xvfb-run -a "$HOME/.local/bin/godot" \
2026-12-16T20:08:49.2828111Z   --rendering-driver opengl3 --audio-driver Dummy \
2026-12-16T20:08:49.2828313Z   --export-debug Linux "build/${MATRIX_LINUX_NAME}"
2026-12-16T20:08:49.2828505Z test -s "build/${MATRIX_LINUX_NAME}"
2026-12-16T20:08:49.2828677Z ls -lh "build/${MATRIX_LINUX_NAME}"
2026-12-16T20:08:49.2854637Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-16T20:08:49.2854963Z env:
2026-12-16T20:08:49.2855081Z   GODOT_VERSION: 4.8
2026-12-16T20:08:49.2855226Z   ANDROID_TARGET: aarch64-linux-android
2026-12-16T20:08:49.2855380Z   ANDROID_ABI: arm64-v8a
2026-12-16T20:08:49.2855515Z   NDK_VERSION: 27.2.12479018
2026-12-16T20:08:49.2855661Z   ANDROID_BUILD_TOOLS_VERSION: 35.0.1
2026-12-16T20:08:49.2855811Z   ANDROID_PLATFORM_VERSION: 35
2026-12-16T20:08:49.2855946Z   OUT_DIR: out
2026-12-16T20:08:49.2856062Z   CARGO_INCREMENTAL: 0
2026-12-16T20:08:49.2856196Z   CARGO_PROFILE_DEV_DEBUG: 0
2026-12-16T20:08:49.2856334Z   CARGO_TERM_COLOR: always
2026-12-16T20:08:49.2856466Z   RUST_BACKTRACE: short
2026-12-16T20:08:49.2856598Z   CARGO_BUILD_WARNINGS: deny
2026-12-16T20:08:49.2856740Z   CARGO_UNSTABLE_SPARSE_REGISTRY: true
2026-12-16T20:08:49.2857035Z   CARGO_REGISTRIES_CRATES_IO_PROTOCOL: sparse
2026-12-16T20:08:49.2857199Z   CACHE_ON_FAILURE: true
2026-12-16T20:08:49.2857381Z   JAVA_HOME: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:08:49.2857639Z   JAVA_HOME_17_X64: /opt/hostedtoolcache/Java_Temurin-Hotspot_jdk/17.0.21-2/x64
2026-12-16T20:08:49.2857858Z   ANDROID_HOME: /usr/local/lib/android/sdk
2026-12-16T20:08:49.2858024Z   ANDROID_SDK_ROOT: /usr/local/lib/android/sdk
2026-12-16T20:08:49.2858221Z   ANDROID_NDK_HOME: /usr/local/lib/android/sdk/ndk/27.2.12479018
2026-12-16T20:08:49.2858411Z   MATRIX_APK_NAME: Bpm.apk
2026-12-16T20:08:49.2858553Z   MATRIX_LINUX_NAME: BpmLinux.zip
2026-12-16T20:08:49.2858693Z ##[endgroup]
2026-12-16T20:08:49.3323847Z Godot Engine v4.8.stable.official.6b1d9928d - https://godotengine.org
2026-12-16T20:08:49.4552226Z WARNING: Could not set V-Sync mode, as changing V-Sync mode is not supported by the graphics driver.
2026-12-16T20:08:49.4552682Z      at: set_use_vsync (platform/linuxbsd/x11/gl_manager_x11.cpp:372)
2026-12-16T20:08:49.4954070Z OpenGL API 4.5 (Core Profile) Mesa 26.0.8-1ubuntu0.3 - Compatibility - Using Device: Mesa - llvmpipe (LLVM 21.1.8, 256 bits)
2026-12-16T20:08:49.4954491Z 
2026-12-16T20:08:49.9336401Z ERROR: Required Vulkan instance extension VK_KHR_surface not found.
2026-12-16T20:08:49.9337093Z    at: _initialize_instance_extensions (drivers/vulkan/rendering_context_driver_vulkan.cpp:494)
2026-12-16T20:08:49.9337622Z ERROR: Condition "err != OK" is true. Returning: err
2026-12-16T20:08:49.9338091Z    at: initialize (drivers/vulkan/rendering_context_driver_vulkan.cpp:918)
2026-12-16T20:08:50.9682782Z [   0% ] first_scan_filesystem | Started Project initialization (5 steps)
2026-12-16T20:08:50.9683996Z [   0% ] first_scan_filesystem | Scanning file structure...
2026-12-16T20:08:50.9684598Z [  16% ] first_scan_filesystem | Loading global class names...
2026-12-16T20:08:50.9692113Z [  33% ] first_scan_filesystem | Verifying GDExtensions...
2026-12-16T20:08:50.9692625Z [  50% ] first_scan_filesystem | Creating autoload scripts...
2026-12-16T20:08:50.9693011Z [  66% ] first_scan_filesystem | Initializing plugins...
2026-12-16T20:08:50.9693387Z [  83% ] first_scan_filesystem | Starting file scan...
2026-12-16T20:08:50.9693698Z [ DONE ] first_scan_filesystem
2026-12-16T20:08:50.9693880Z 
2026-12-16T20:08:51.1843635Z [   0% ] export | Started Exporting for Android (105 steps)
2026-12-16T20:08:51.1844126Z 0 param: --xr_mode_regular
2026-12-16T20:08:51.1844388Z 1 param: --xr-mode
2026-12-16T20:08:51.1844639Z 2 param: off
2026-12-16T20:08:51.1844995Z 3 param: --fullscreen
2026-12-16T20:08:51.1845166Z 4 param: --background_color
2026-12-16T20:08:51.1845327Z 5 param: #000000
2026-12-16T20:08:51.1845698Z ERROR: No project icon specified. Please specify one in the Project Settings under Application -> Config -> Icon
2026-12-16T20:08:51.1846098Z    at: load_icon_refs (platform/android/export/export_plugin.cpp:1877)
2026-12-16T20:08:51.4066408Z [   0% ] export | Creating APK...
2026-12-16T20:08:51.4266797Z ADDING: classes.dex
2026-12-16T20:08:51.5909195Z ADDING: classes10.dex
2026-12-16T20:08:51.5918769Z ADDING: classes11.dex
2026-12-16T20:08:51.5933962Z ADDING: classes12.dex
2026-12-16T20:08:51.5943776Z ADDING: classes13.dex
2026-12-16T20:08:51.5944882Z ADDING: classes2.dex
2026-12-16T20:08:51.5947721Z ADDING: classes3.dex
2026-12-16T20:08:51.5964563Z ADDING: classes4.dex
2026-12-16T20:08:51.5984259Z ADDING: classes5.dex
2026-12-16T20:08:51.5992483Z ADDING: classes6.dex
2026-12-16T20:08:51.6011941Z ADDING: classes7.dex
2026-12-16T20:08:51.6064321Z ADDING: classes8.dex
2026-12-16T20:08:51.6069970Z ADDING: classes9.dex
2026-12-16T20:08:51.6112050Z ADDING: lib/arm64-v8a/libc++_shared.so
2026-12-16T20:08:51.8690098Z ADDING: lib/arm64-v8a/libgodot_android.so
2026-12-16T20:08:54.4019733Z Adding application metadata org.godotengine.rendering.method
2026-12-16T20:08:54.4020296Z Adding application metadata org.godotengine.editor.version
2026-12-16T20:08:54.4020758Z Adding permission android.permission.ACCESS_NETWORK_STATE
2026-12-16T20:08:54.4021131Z ADDING: AndroidManifest.xml
2026-12-16T20:08:54.4022444Z ADDING: res/anim-v21/fragment_fast_out_extra_slow_in.xml
2026-12-16T20:08:54.4022889Z ADDING: res/animator/fragment_close_enter.xml
2026-12-16T20:08:54.4023875Z ADDING: res/animator/fragment_close_exit.xml
2026-12-16T20:08:54.4024790Z ADDING: res/animator/fragment_fade_enter.xml
2026-12-16T20:08:54.4025104Z ADDING: res/animator/fragment_fade_exit.xml
2026-12-16T20:08:54.4025611Z ADDING: res/animator/fragment_open_enter.xml
2026-12-16T20:08:54.4026149Z ADDING: res/animator/fragment_open_exit.xml
2026-12-16T20:08:54.4026787Z ADDING: res/drawable-hdpi-v4/notification_bg_low_normal.9.png
2026-12-16T20:08:54.4027271Z ADDING: res/drawable-hdpi-v4/notification_bg_low_pressed.9.png
2026-12-16T20:08:54.4027725Z ADDING: res/drawable-hdpi-v4/notification_bg_normal.9.png
2026-12-16T20:08:54.4028165Z ADDING: res/drawable-hdpi-v4/notification_bg_normal_pressed.9.png
2026-12-16T20:08:54.4028662Z ADDING: res/drawable-hdpi-v4/notify_panel_notification_icon_bg.png
2026-12-16T20:08:54.4028960Z ADDING: res/drawable-mdpi-v4/notification_bg_low_normal.9.png
2026-12-16T20:08:54.4029302Z ADDING: res/drawable-mdpi-v4/notification_bg_low_pressed.9.png
2026-12-16T20:08:54.4029602Z ADDING: res/drawable-mdpi-v4/notification_bg_normal.9.png
2026-12-16T20:08:54.4029940Z ADDING: res/drawable-mdpi-v4/notification_bg_normal_pressed.9.png
2026-12-16T20:08:54.4030257Z ADDING: res/drawable-mdpi-v4/notify_panel_notification_icon_bg.png
2026-12-16T20:08:54.4031165Z ADDING: res/drawable-v21/notification_action_background.xml
2026-12-16T20:08:54.4031561Z ADDING: res/drawable-v23/compat_splash_screen.xml
2026-12-16T20:08:54.4031920Z ADDING: res/drawable-v23/compat_splash_screen_no_icon_background.xml
2026-12-16T20:08:54.4032223Z ADDING: res/drawable-xhdpi-v4/notification_bg_low_normal.9.png
2026-12-16T20:08:54.4032595Z ADDING: res/drawable-xhdpi-v4/notification_bg_low_pressed.9.png
2026-12-16T20:08:54.4032976Z ADDING: res/drawable-xhdpi-v4/notification_bg_normal.9.png
2026-12-16T20:08:54.4033358Z ADDING: res/drawable-xhdpi-v4/notification_bg_normal_pressed.9.png
2026-12-16T20:08:54.4033829Z ADDING: res/drawable-xhdpi-v4/notify_panel_notification_icon_bg.png
2026-12-16T20:08:54.4034152Z ADDING: res/drawable/icon_background.xml
2026-12-16T20:08:54.4034415Z ADDING: res/drawable/notification_bg.xml
2026-12-16T20:08:54.4034621Z ADDING: res/drawable/notification_bg_low.xml
2026-12-16T20:08:54.4035064Z ADDING: res/drawable/notification_icon_background.xml
2026-12-16T20:08:54.4035308Z ADDING: res/drawable/notification_tile_bg.xml
2026-12-16T20:08:54.4035658Z ADDING: res/drawable/splash_branding_image.webp
2026-12-16T20:08:54.4035980Z ADDING: res/drawable/splash_icon.webp
2026-12-16T20:08:54.4036192Z ADDING: res/layout-v21/notification_action.xml
2026-12-16T20:08:54.4036431Z ADDING: res/layout-v21/notification_action_tombstone.xml
2026-12-16T20:08:54.4036817Z ADDING: res/layout-v21/notification_template_custom_big.xml
2026-12-16T20:08:54.4037114Z ADDING: res/layout-v21/notification_template_icon_group.xml
2026-12-16T20:08:54.4037438Z ADDING: res/layout/custom_dialog.xml
2026-12-16T20:08:54.4037934Z ADDING: res/layout/godot_app_layout.xml
2026-12-16T20:08:54.4038353Z ADDING: res/layout/notification_template_part_chronometer.xml
2026-12-16T20:08:54.4038749Z ADDING: res/layout/notification_template_part_time.xml
2026-12-16T20:08:54.4039161Z ADDING: res/layout/remote_godot_fragment_layout.xml
2026-12-16T20:08:54.4039637Z ADDING: res/layout/snackbar.xml
2026-12-16T20:08:54.4040396Z ADDING: res/layout/splash_screen_view.xml
2026-12-16T20:08:54.4040937Z ADDING: res/mipmap-anydpi-v26/icon.xml
2026-12-16T20:08:54.4041397Z ADDING: res/mipmap-hdpi-v4/icon.webp
2026-12-16T20:08:54.4041760Z ADDING: res/mipmap-hdpi-v4/icon_background.webp
2026-12-16T20:08:54.4042297Z ADDING: res/mipmap-hdpi-v4/icon_foreground.webp
2026-12-16T20:08:54.4042658Z ADDING: res/mipmap-hdpi-v4/icon_monochrome.webp
2026-12-16T20:08:54.4042996Z ADDING: res/mipmap-mdpi-v4/icon.webp
2026-12-16T20:08:54.4043356Z ADDING: res/mipmap-mdpi-v4/icon_background.webp
2026-12-16T20:08:54.4043736Z ADDING: res/mipmap-mdpi-v4/icon_foreground.webp
2026-12-16T20:08:54.4044057Z ADDING: res/mipmap-mdpi-v4/icon_monochrome.webp
2026-12-16T20:08:54.4044416Z ADDING: res/mipmap-xhdpi-v4/icon.webp
2026-12-16T20:08:54.4044853Z ADDING: res/mipmap-xhdpi-v4/icon_background.webp
2026-12-16T20:08:54.4045204Z ADDING: res/mipmap-xhdpi-v4/icon_foreground.webp
2026-12-16T20:08:54.4045562Z ADDING: res/mipmap-xhdpi-v4/icon_monochrome.webp
2026-12-16T20:08:54.4045909Z ADDING: res/mipmap-xxhdpi-v4/icon.webp
2026-12-16T20:08:54.4046261Z ADDING: res/mipmap-xxhdpi-v4/icon_background.webp
2026-12-16T20:08:54.4046591Z ADDING: res/mipmap-xxhdpi-v4/icon_foreground.webp
2026-12-16T20:08:54.4047020Z ADDING: res/mipmap-xxhdpi-v4/icon_monochrome.webp
2026-12-16T20:08:54.4047395Z ADDING: res/mipmap-xxxhdpi-v4/icon.webp
2026-12-16T20:08:54.4047625Z ADDING: res/mipmap-xxxhdpi-v4/icon_background.webp
2026-12-16T20:08:54.4047862Z ADDING: res/mipmap-xxxhdpi-v4/icon_foreground.webp
2026-12-16T20:08:54.4048097Z ADDING: res/mipmap-xxxhdpi-v4/icon_monochrome.webp
2026-12-16T20:08:54.4048294Z ADDING: res/mipmap/icon.webp
2026-12-16T20:08:54.4048481Z ADDING: res/mipmap/icon_background.webp
2026-12-16T20:08:54.4048679Z ADDING: res/mipmap/icon_foreground.webp
2026-12-16T20:08:54.4048872Z ADDING: res/mipmap/icon_monochrome.webp
2026-12-16T20:08:54.4049068Z ADDING: res/xml/godot_provider_paths.xml
2026-12-16T20:08:54.4049397Z ADDING: resources.arsc
2026-12-16T20:08:54.4050234Z ADDING: DebugProbesKt.bin
2026-12-16T20:08:54.4052132Z ADDING: kotlin/annotation/annotation.kotlin_builtins
2026-12-16T20:08:54.4052679Z ADDING: kotlin/collections/collections.kotlin_builtins
2026-12-16T20:08:54.4053944Z ADDING: kotlin/concurrent/atomics/atomics.kotlin_builtins
2026-12-16T20:08:54.4054800Z ADDING: kotlin/coroutines/coroutines.kotlin_builtins
2026-12-16T20:08:54.4055208Z ADDING: kotlin/internal/internal.kotlin_builtins
2026-12-16T20:08:54.4056252Z ADDING: kotlin/kotlin.kotlin_builtins
2026-12-16T20:08:54.4059383Z ADDING: kotlin/ranges/ranges.kotlin_builtins
2026-12-16T20:08:54.4060287Z ADDING: kotlin/reflect/reflect.kotlin_builtins
2026-12-16T20:08:54.4061575Z [   0% ] export | Adding files...
2026-12-16T20:08:54.4221364Z [  97% ] export | Aligning APK...
2026-12-16T20:08:54.4737336Z [  98% ] export | Signing debug APK...
2026-12-16T20:08:54.5934364Z Signing binary using: 
2026-12-16T20:08:54.5935639Z /usr/local/lib/android/sdk/build-tools/36.0.0/apksigner sign --verbose --ks <REDACTED> --ks-pass pass:<REDACTED> --ks-key-alias <REDACTED> /home/runner/work/godot-tetris/godot-tetris/godot/bpm/build/Bpm.apk
2026-12-16T20:08:55.4206399Z Signed
2026-12-16T20:08:55.4206634Z 
2026-12-16T20:08:55.4207139Z [  99% ] export | Verifying APK...
2026-12-16T20:08:55.6512609Z [ DONE ] export
2026-12-16T20:08:55.6512908Z 
2026-12-16T20:08:56.3999000Z -rw-r--r-- 1 runner runner 27M Dec 16 20:08 build/Bpm.apk
2026-12-16T20:08:56.4420362Z Godot Engine v4.8.stable.official.6b1d9928d - https://godotengine.org
2026-12-16T20:08:56.5842929Z WARNING: Could not set V-Sync mode, as changing V-Sync mode is not supported by the graphics driver.
2026-12-16T20:08:56.5843583Z      at: set_use_vsync (platform/linuxbsd/x11/gl_manager_x11.cpp:372)
2026-12-16T20:08:56.6276172Z OpenGL API 4.5 (Core Profile) Mesa 26.0.8-1ubuntu0.3 - Compatibility - Using Device: Mesa - llvmpipe (LLVM 21.1.8, 256 bits)
2026-12-16T20:08:56.6276647Z 
2026-12-16T20:08:57.0980958Z ERROR: Required Vulkan instance extension VK_KHR_surface not found.
2026-12-16T20:08:57.0981704Z    at: _initialize_instance_extensions (drivers/vulkan/rendering_context_driver_vulkan.cpp:494)
2026-12-16T20:08:57.0982750Z ERROR: Condition "err != OK" is true. Returning: err
2026-12-16T20:08:57.0983366Z    at: initialize (drivers/vulkan/rendering_context_driver_vulkan.cpp:918)
2026-12-16T20:08:58.2216835Z [   0% ] first_scan_filesystem | Started Project initialization (5 steps)
2026-12-16T20:08:58.2217524Z [   0% ] first_scan_filesystem | Scanning file structure...
2026-12-16T20:08:58.2218179Z [  16% ] first_scan_filesystem | Loading global class names...
2026-12-16T20:08:58.2226784Z [  33% ] first_scan_filesystem | Verifying GDExtensions...
2026-12-16T20:08:58.2227411Z [  50% ] first_scan_filesystem | Creating autoload scripts...
2026-12-16T20:08:58.2228025Z [  66% ] first_scan_filesystem | Initializing plugins...
2026-12-16T20:08:58.2228565Z [  83% ] first_scan_filesystem | Starting file scan...
2026-12-16T20:08:58.2229020Z [ DONE ] first_scan_filesystem
2026-12-16T20:08:58.2229301Z 
2026-12-16T20:08:58.3912060Z ERROR: Cannot export project with preset "Linux" due to configuration errors:
2026-12-16T20:08:58.3912583Z No export template found at the expected path:
2026-12-16T20:08:58.3913006Z /home/runner/.local/share/godot/export_templates/4.8.stable/linux_debug.x86_64
2026-12-16T20:08:58.3913298Z No export template found at the expected path:
2026-12-16T20:08:58.3913622Z /home/runner/.local/share/godot/export_templates/4.8.stable/linux_release.x86_64
2026-12-16T20:08:58.3913805Z 
2026-12-16T20:08:58.3913930Z    at: _fs_changed (editor/editor_node.cpp:1471)
2026-12-16T20:08:58.3915428Z ERROR: Project export for preset "Linux" failed.
2026-12-16T20:08:58.3916131Z    at: _fs_changed (editor/editor_node.cpp:1487)
2026-12-16T20:08:59.1839361Z ##[error]Process completed with exit code 1.
2026-12-16T20:08:59.1927124Z Post job cleanup.
2026-12-16T20:08:59.2910717Z (node:3407) [DEP0040] DeprecationWarning: The `punycode` module is deprecated. Please use a userland alternative instead.
2026-12-16T20:08:59.2911235Z (Use `node --trace-deprecation ...` to show where the warning was created)
2026-12-16T20:08:59.4028924Z Post job cleanup.
2026-12-16T20:08:59.4032645Z ##[start-action display=Setup Rust Caching;id=__6d2cfd80-1b0b-4ddc-8d87-88261742e783.__Swatinem_rust-cache]
2026-12-16T20:08:59.5124340Z Post job cleanup.
2026-12-16T20:08:59.6036299Z Cache up-to-date.
2026-12-16T20:08:59.6157133Z ##[end-action id=__6d2cfd80-1b0b-4ddc-8d87-88261742e783.__Swatinem_rust-cache;outcome=success;conclusion=success;duration_ms=212]
2026-12-16T20:08:59.6422579Z Post job cleanup.
2026-12-16T20:08:59.7030872Z [command]/usr/bin/git version
2026-12-16T20:08:59.7067250Z git version 2.56.1
2026-12-16T20:08:59.7093075Z Temporarily overriding HOME='/home/runner/work/_temp/b8bdffc1-eae3-4653-955f-cf044880d9be' before making global git config changes
2026-12-16T20:08:59.7093976Z Adding repository directory to the temporary git global config as a safe directory
2026-12-16T20:08:59.7096852Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/godot-tetris/godot-tetris
2026-12-16T20:08:59.7676226Z Removing SSH command configuration
2026-12-16T20:08:59.7676774Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-16T20:08:59.7727896Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-16T20:08:59.7979007Z Removing HTTP extra header
2026-12-16T20:08:59.7983132Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-16T20:08:59.8016502Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-16T20:08:59.8250786Z Removing includeIf entries pointing to credentials config files
2026-12-16T20:08:59.8257747Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-16T20:08:59.8282669Z includeif.gitdir:/home/runner/work/godot-tetris/godot-tetris/.git.path
2026-12-16T20:08:59.8283202Z includeif.gitdir:/home/runner/work/godot-tetris/godot-tetris/.git/worktrees/*.path
2026-12-16T20:08:59.8283637Z includeif.gitdir:/github/workspace/.git.path
2026-12-16T20:08:59.8284032Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-16T20:08:59.8290391Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/godot-tetris/godot-tetris/.git.path
2026-12-16T20:08:59.8312731Z /home/runner/work/_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:08:59.8322194Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/godot-tetris/godot-tetris/.git.path /home/runner/work/_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:08:59.8826243Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/godot-tetris/godot-tetris/.git/worktrees/*.path
2026-12-16T20:08:59.8858130Z /home/runner/work/_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:08:59.8868394Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/godot-tetris/godot-tetris/.git/worktrees/*.path /home/runner/work/_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:09:00.0024338Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-16T20:09:00.0051783Z /github/runner_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:09:00.0059305Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path /github/runner_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:09:00.1222354Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-16T20:09:00.1249225Z /github/runner_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:09:00.1262418Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path /github/runner_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config
2026-12-16T20:09:00.2424322Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-16T20:09:00.2659325Z Removing credentials config '/home/runner/work/_temp/git-credentials-65fe2f8f-abe9-498d-846d-3c9a4b74cc2c.config'
2026-12-16T20:09:00.2801147Z Cleaning up orphan processes
2026-12-16T20:09:00.3011577Z Terminate orphan process: pid (3046) (adb)
2026-12-16T20:09:00.3076808Z ##[warning]Node.js 20 is deprecated. The following actions target Node.js 20 but are being forced to run on Node.js 24: actions/setup-java@v4. For more information see: https://github.blog/changelog/2025-09-19-deprecation-of-node-20-on-github-actions-runners/
