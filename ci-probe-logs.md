# CI probe logs — run 49035153280 (event pull_request)

## job fmt — success
```
﻿2026-12-12T22:35:14.6627475Z Current runner version: '2.338.2'
2026-12-12T22:35:14.6646890Z ##[group]Runner Image Provisioner
2026-12-12T22:35:14.6647561Z Hosted Compute Agent
2026-12-12T22:35:14.6648058Z Version: 20261111.635
2026-12-12T22:35:14.6648503Z Commit: b8a594ea514ff44cadb5342986c68b1eac6e22ed
2026-12-12T22:35:14.6649013Z Build Date: 2026-11-11T01:49:01Z
2026-12-12T22:35:14.6649523Z Worker ID: {a04c136e-c726-4feb-9ae4-eb9eeb682f70}
2026-12-12T22:35:14.6650019Z Region: us-west-2
2026-12-12T22:35:14.6650461Z Cloud: AWS
2026-12-12T22:35:14.6650826Z ##[endgroup]
2026-12-12T22:35:14.6651704Z ##[group]Operating System
2026-12-12T22:35:14.6652150Z Ubuntu
2026-12-12T22:35:14.6652514Z 26.04.1
2026-12-12T22:35:14.6652886Z LTS
2026-12-12T22:35:14.6653510Z ##[endgroup]
2026-12-12T22:35:14.6653898Z ##[group]Runner Image
2026-12-12T22:35:14.6654339Z Image: ubuntu-26.04
2026-12-12T22:35:14.6654780Z Version: 20261129.15.1
2026-12-12T22:35:14.6655844Z Included Software: https://github.com/actions/runner-images/blob/ubuntu26/20261129.15/images/ubuntu/Ubuntu2604-Readme.md
2026-12-12T22:35:14.6656952Z Image Release: https://github.com/actions/runner-images/releases/tag/ubuntu26%2F20261129.15
2026-12-12T22:35:14.6657696Z ##[endgroup]
2026-12-12T22:35:14.6658640Z ##[group]GITHUB_TOKEN Permissions
2026-12-12T22:35:14.6660314Z Actions: read
2026-12-12T22:35:14.6660718Z Contents: write
2026-12-12T22:35:14.6661119Z Metadata: read
2026-12-12T22:35:14.6661519Z PullRequests: write
2026-12-12T22:35:14.6661936Z ##[endgroup]
2026-12-12T22:35:14.6663727Z Secret source: Actions
2026-12-12T22:35:14.6664377Z Cache mode: write
2026-12-12T22:35:14.6664972Z Prepare workflow directory
2026-12-12T22:35:14.6932814Z Prepare all required actions
2026-12-12T22:35:14.6970081Z Getting action download info
2026-12-12T22:35:15.1262306Z Download action repository 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1' (SHA:3d3c42e5aac5ba805825da76410c181273ba90b1)
2026-12-12T22:35:16.0700849Z Download action repository 'Swatinem/rust-cache@eedcf2fb1c22f010a0eb66b92f378c110977f266' (SHA:eedcf2fb1c22f010a0eb66b92f378c110977f266)
2026-12-12T22:35:16.4932328Z Complete job name: fmt
2026-12-12T22:35:16.5647716Z ##[group]Run actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
2026-12-12T22:35:16.5648996Z with:
2026-12-12T22:35:16.5649757Z   repository: chussenot/stexo
2026-12-12T22:35:16.5655729Z   token: ***
2026-12-12T22:35:16.5656487Z   ssh-strict: true
2026-12-12T22:35:16.5657243Z   ssh-user: git
2026-12-12T22:35:16.5657976Z   persist-credentials: true
2026-12-12T22:35:16.5658747Z   clean: true
2026-12-12T22:35:16.5659466Z   sparse-checkout-cone-mode: true
2026-12-12T22:35:16.5660326Z   fetch-depth: 1
2026-12-12T22:35:16.5661035Z   fetch-tags: false
2026-12-12T22:35:16.5661749Z   show-progress: true
2026-12-12T22:35:16.5662509Z   lfs: false
2026-12-12T22:35:16.5663310Z   submodules: false
2026-12-12T22:35:16.5664061Z   set-safe-directory: true
2026-12-12T22:35:16.5664937Z   allow-unsafe-pr-checkout: false
2026-12-12T22:35:16.5665939Z env:
2026-12-12T22:35:16.5666598Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:16.5667397Z ##[endgroup]
2026-12-12T22:35:19.2290061Z Syncing repository: chussenot/stexo
2026-12-12T22:35:19.2291720Z ##[group]Getting Git version info
2026-12-12T22:35:19.2292215Z Working directory is '/home/runner/work/stexo/stexo'
2026-12-12T22:35:19.2292879Z [command]/usr/bin/git version
2026-12-12T22:35:19.2294912Z git version 2.56.1
2026-12-12T22:35:19.2308709Z ##[endgroup]
2026-12-12T22:35:19.2316949Z Temporarily overriding HOME='/home/runner/work/_temp/a545ce97-5f20-4fc1-99d6-7413504eebdc' before making global git config changes
2026-12-12T22:35:19.2317920Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:19.2326308Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:19.2717113Z Deleting the contents of '/home/runner/work/stexo/stexo'
2026-12-12T22:35:19.2719040Z ##[group]Determining repository object format
2026-12-12T22:35:19.2720100Z ##[endgroup]
2026-12-12T22:35:19.2721065Z ##[group]Initializing the repository
2026-12-12T22:35:19.2723670Z [command]/usr/bin/git init /home/runner/work/stexo/stexo
2026-12-12T22:35:19.2816643Z hint: Using 'master' as the name for the initial branch. This default branch name
2026-12-12T22:35:19.2817554Z hint: will change to "main" in Git 3.0. To configure the initial branch name
2026-12-12T22:35:19.2817972Z hint: to use in all of your new repositories, which will suppress this warning,
2026-12-12T22:35:19.2818294Z hint: call:
2026-12-12T22:35:19.2818472Z hint:
2026-12-12T22:35:19.2818736Z hint: 	git config --global init.defaultBranch <name>
2026-12-12T22:35:19.2818996Z hint:
2026-12-12T22:35:19.2819259Z hint: Names commonly chosen instead of 'master' are 'main', 'trunk' and
2026-12-12T22:35:19.2819654Z hint: 'development'. The just-created branch can be renamed via this command:
2026-12-12T22:35:19.2819972Z hint:
2026-12-12T22:35:19.2820163Z hint: 	git branch -m <name>
2026-12-12T22:35:19.2820377Z hint:
2026-12-12T22:35:19.2820669Z hint: Disable this message with "git config set advice.defaultBranchName false"
2026-12-12T22:35:19.2834166Z Initialized empty Git repository in /home/runner/work/stexo/stexo/.git/
2026-12-12T22:35:19.2842088Z [command]/usr/bin/git remote add origin https://github.com/chussenot/stexo
2026-12-12T22:35:19.2899996Z ##[endgroup]
2026-12-12T22:35:19.2900709Z ##[group]Disabling automatic garbage collection
2026-12-12T22:35:19.2901277Z [command]/usr/bin/git config --local gc.auto 0
2026-12-12T22:35:19.2919896Z ##[endgroup]
2026-12-12T22:35:19.2920527Z ##[group]Setting up auth
2026-12-12T22:35:19.2920990Z Removing SSH command configuration
2026-12-12T22:35:19.2925948Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:19.2949971Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:19.4209890Z Removing HTTP extra header
2026-12-12T22:35:19.4216176Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:19.4238846Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:19.4412614Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:19.4419229Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:19.4441824Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:19.4618314Z [command]/usr/bin/git config --file /home/runner/work/_temp/git-credentials-359522e7-fbee-4047-84b9-fe959c64280f.config http.https://github.com/.extraheader AUTHORIZATION: basic ***
2026-12-12T22:35:19.4644292Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git.path /home/runner/work/_temp/git-credentials-359522e7-fbee-4047-84b9-fe959c64280f.config
2026-12-12T22:35:19.4665398Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path /home/runner/work/_temp/git-credentials-359522e7-fbee-4047-84b9-fe959c64280f.config
2026-12-12T22:35:19.4688448Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git.path /github/runner_temp/git-credentials-359522e7-fbee-4047-84b9-fe959c64280f.config
2026-12-12T22:35:19.4710442Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git/worktrees/*.path /github/runner_temp/git-credentials-359522e7-fbee-4047-84b9-fe959c64280f.config
2026-12-12T22:35:19.4728791Z ##[endgroup]
2026-12-12T22:35:19.4729299Z ##[group]Fetching the repository
2026-12-12T22:35:19.4734216Z [command]/usr/bin/git -c protocol.version=2 fetch --no-tags --prune --no-recurse-submodules --depth=1 origin +3c90138d466d43fb80bef36f70b36068a719b549:refs/remotes/pull/1/merge
2026-12-12T22:35:19.8077003Z From https://github.com/chussenot/stexo
2026-12-12T22:35:19.8077949Z  * [new ref]         3c90138d466d43fb80bef36f70b36068a719b549 -> pull/1/merge
2026-12-12T22:35:19.8080709Z ##[endgroup]
2026-12-12T22:35:19.8081551Z ##[group]Determining the checkout info
2026-12-12T22:35:19.8082200Z ##[endgroup]
2026-12-12T22:35:19.8087033Z [command]/usr/bin/git sparse-checkout disable
2026-12-12T22:35:19.8128080Z [command]/usr/bin/git config --local --unset-all extensions.worktreeConfig
2026-12-12T22:35:19.8147957Z ##[group]Checking out the ref
2026-12-12T22:35:19.8150652Z [command]/usr/bin/git checkout --progress --force refs/remotes/pull/1/merge
2026-12-12T22:35:19.8208932Z Note: switching to 'refs/remotes/pull/1/merge'.
2026-12-12T22:35:19.8209196Z 
2026-12-12T22:35:19.8209388Z You are in 'detached HEAD' state. You can look around, make experimental
2026-12-12T22:35:19.8209768Z changes and commit them, and you can discard any commits you make in this
2026-12-12T22:35:19.8210154Z state without impacting any branches by switching back to a branch.
2026-12-12T22:35:19.8210350Z 
2026-12-12T22:35:19.8210501Z If you want to create a new branch to retain commits you create, you may
2026-12-12T22:35:19.8210820Z do so (now or later) by using -c with the switch command. Example:
2026-12-12T22:35:19.8211002Z 
2026-12-12T22:35:19.8211088Z   git switch -c <new-branch-name>
2026-12-12T22:35:19.8211217Z 
2026-12-12T22:35:19.8211343Z Or undo this operation with:
2026-12-12T22:35:19.8211623Z 
2026-12-12T22:35:19.8211722Z   git switch -
2026-12-12T22:35:19.8211871Z 
2026-12-12T22:35:19.8212091Z Turn off this advice by setting config variable advice.detachedHead to false
2026-12-12T22:35:19.8212393Z 
2026-12-12T22:35:19.8212762Z HEAD is now at 3c90138 Merge 005eaaa78ee98b1b2f61b6ff58d7e5bf09fdff3d into efb028265bf102cbc0c0bd80bf1f40524b574d96
2026-12-12T22:35:19.8249715Z ##[endgroup]
2026-12-12T22:35:19.8252132Z [command]/usr/bin/git log -1 --format=%H
2026-12-12T22:35:19.8269569Z 3c90138d466d43fb80bef36f70b36068a719b549
2026-12-12T22:35:19.8448832Z ##[group]Run Swatinem/rust-cache@eedcf2fb1c22f010a0eb66b92f378c110977f266
2026-12-12T22:35:19.8449146Z with:
2026-12-12T22:35:19.8449311Z   prefix-key: v0-rust
2026-12-12T22:35:19.8449493Z   add-job-id-key: true
2026-12-12T22:35:19.8449685Z   add-rust-environment-hash-key: true
2026-12-12T22:35:19.8449896Z   cache-targets: true
2026-12-12T22:35:19.8450070Z   cache-all-crates: false
2026-12-12T22:35:19.8450288Z   cache-workspace-crates: false
2026-12-12T22:35:19.8450485Z   save-if: true
2026-12-12T22:35:19.8450653Z   cache-provider: github
2026-12-12T22:35:19.8450835Z   cache-bin: true
2026-12-12T22:35:19.8450995Z   lookup-only: false
2026-12-12T22:35:19.8451161Z   cmd-format: {0}
2026-12-12T22:35:19.8451313Z env:
2026-12-12T22:35:19.8451466Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:19.8451643Z ##[endgroup]
2026-12-12T22:35:23.6988980Z ##[group]Cache Configuration
2026-12-12T22:35:23.6989609Z Cache Provider:
2026-12-12T22:35:23.6989881Z     github
2026-12-12T22:35:23.6990438Z Workspaces:
2026-12-12T22:35:23.6990776Z     /home/runner/work/stexo/stexo
2026-12-12T22:35:23.6991160Z Cache Paths:
2026-12-12T22:35:23.6991448Z     /home/runner/.cargo/bin
2026-12-12T22:35:23.6991797Z     /home/runner/.cargo/.crates.toml
2026-12-12T22:35:23.6992230Z     /home/runner/.cargo/.crates2.json
2026-12-12T22:35:23.6992569Z     /home/runner/.cargo/registry
2026-12-12T22:35:23.6993263Z     /home/runner/.cargo/git
2026-12-12T22:35:23.6993595Z     /home/runner/work/stexo/stexo/target
2026-12-12T22:35:23.6993903Z Restore Key:
2026-12-12T22:35:23.6994164Z     v0-rust-fmt-Linux-x64-384145ca
2026-12-12T22:35:23.6994432Z Cache Key:
2026-12-12T22:35:23.6994680Z     v0-rust-fmt-Linux-x64-384145ca-db269fe2
2026-12-12T22:35:23.6994970Z .. Prefix:
2026-12-12T22:35:23.6995213Z   - v0-rust-fmt-Linux-x64
2026-12-12T22:35:23.6995486Z .. Environment considered:
2026-12-12T22:35:23.6995736Z   - Rust Versions:
2026-12-12T22:35:23.6996082Z     - 1.100.1 x86_64-unknown-linux-gnu 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf
2026-12-12T22:35:23.6996896Z   - CARGO_INCREMENTAL
2026-12-12T22:35:23.6997187Z   - CARGO_TERM_COLOR
2026-12-12T22:35:23.6997437Z .. Lockfiles considered:
2026-12-12T22:35:23.6997703Z   - /home/runner/work/stexo/stexo/Cargo.toml
2026-12-12T22:35:23.6998265Z ##[endgroup]
2026-12-12T22:35:23.6998401Z 
2026-12-12T22:35:23.6998492Z ... Restoring cache ...
2026-12-12T22:35:23.9413634Z Cache hit for: v0-rust-fmt-Linux-x64-384145ca-db269fe2
2026-12-12T22:35:25.2883175Z Received 0 of 10313418 (0.0%), 0.0 MBs/sec
2026-12-12T22:35:25.8863963Z Received 10313418 of 10313418 (100.0%), 6.1 MBs/sec
2026-12-12T22:35:25.8864360Z Cache Size: ~10 MB (10313418 B)
2026-12-12T22:35:25.8880435Z [command]/usr/bin/tar -xf /home/runner/work/_temp/3bda261b-cf23-4665-a9c7-f4d48403421a/cache.tzst -P -C /home/runner/work/stexo/stexo --use-compress-program unzstd
2026-12-12T22:35:25.9187344Z Cache restored successfully
2026-12-12T22:35:25.9192639Z Restored from cache key "v0-rust-fmt-Linux-x64-384145ca-db269fe2" full match: true.
2026-12-12T22:35:25.9287523Z ##[group]Run cargo fmt
2026-12-12T22:35:25.9287800Z [36;1mcargo fmt[0m
2026-12-12T22:35:25.9288041Z [36;1mgit config user.email "ci-probe@stexo.local"[0m
2026-12-12T22:35:25.9288307Z [36;1mgit config user.name "ci-probe"[0m
2026-12-12T22:35:25.9288518Z [36;1mgit add -u[0m
2026-12-12T22:35:25.9288748Z [36;1mgit commit -m "style: apply cargo fmt [skip ci]" || true[0m
2026-12-12T22:35:25.9289060Z [36;1mgit push origin "HEAD:refs/heads/ci/phase2-checks" || true[0m
2026-12-12T22:35:25.9311048Z shell: /usr/bin/bash -e {0}
2026-12-12T22:35:25.9311257Z env:
2026-12-12T22:35:25.9311423Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:25.9311609Z   CACHE_ON_FAILURE: false
2026-12-12T22:35:25.9311797Z   CARGO_INCREMENTAL: 0
2026-12-12T22:35:25.9311969Z ##[endgroup]
2026-12-12T22:35:27.0994700Z HEAD detached at pull/1/merge
2026-12-12T22:35:27.0995023Z nothing to commit, working tree clean
2026-12-12T22:35:27.5460990Z To https://github.com/chussenot/stexo
2026-12-12T22:35:27.5461528Z  ! [rejected]        HEAD -> ci/phase2-checks (fetch first)
2026-12-12T22:35:27.5461939Z error: failed to push some refs to 'https://github.com/chussenot/stexo'
2026-12-12T22:35:27.5470379Z hint: Updates were rejected because the remote contains work that you do not
2026-12-12T22:35:27.5470894Z hint: have locally. This is usually caused by another repository pushing to
2026-12-12T22:35:27.5471324Z hint: the same ref. If you want to integrate the remote changes, use
2026-12-12T22:35:27.5471696Z hint: 'git pull' before pushing again.
2026-12-12T22:35:27.5472020Z hint: See the 'Note about fast-forwards' in 'git push --help' for details.
2026-12-12T22:35:27.5503960Z ##[group]Run cargo fmt --check
2026-12-12T22:35:27.5504218Z [36;1mcargo fmt --check[0m
2026-12-12T22:35:27.5521950Z shell: /usr/bin/bash -e {0}
2026-12-12T22:35:27.5522141Z env:
2026-12-12T22:35:27.5522303Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:27.5522483Z   CACHE_ON_FAILURE: false
2026-12-12T22:35:27.5522661Z   CARGO_INCREMENTAL: 0
2026-12-12T22:35:27.5522844Z ##[endgroup]
2026-12-12T22:35:27.6023431Z Post job cleanup.
2026-12-12T22:35:27.6904136Z Cache up-to-date.
2026-12-12T22:35:27.7015268Z Post job cleanup.
2026-12-12T22:35:27.7692777Z [command]/usr/bin/git version
2026-12-12T22:35:27.7723910Z git version 2.56.1
2026-12-12T22:35:27.7746671Z Temporarily overriding HOME='/home/runner/work/_temp/c26ffa70-01a9-42f4-a75a-142735c2daf6' before making global git config changes
2026-12-12T22:35:27.7747592Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:27.7749896Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:27.7774111Z Removing SSH command configuration
2026-12-12T22:35:27.7778756Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:27.7802014Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:27.7995586Z Removing HTTP extra header
2026-12-12T22:35:27.7998836Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:27.8031585Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:27.8229644Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:27.8234409Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:27.8251093Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:27.8251452Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:27.8251755Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:27.8252028Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:27.8257714Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:27.8273988Z /home/runner/work/_temp/git-credentials-359522e7-fbee-4047-84b9-fe959c64280f.config
2026-12-12T22:35:27.8281499Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-359522e7\-fbee\-4047\-84b9\-fe959c64280f\.config
2026-12-12T22:35:27.8314308Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:27.8334811Z /home/runner/work/_temp/git-credentials-359522e7-fbee-4047-84b9-fe959c64280f.config
2026-12-12T22:35:27.8347775Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-359522e7\-fbee\-4047\-84b9\-fe959c64280f\.config
2026-12-12T22:35:27.8368249Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:27.8391211Z /github/runner_temp/git-credentials-359522e7-fbee-4047-84b9-fe959c64280f.config
2026-12-12T22:35:27.8396733Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-359522e7\-fbee\-4047\-84b9\-fe959c64280f\.config
2026-12-12T22:35:27.8420126Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:27.8434734Z /github/runner_temp/git-credentials-359522e7-fbee-4047-84b9-fe959c64280f.config
2026-12-12T22:35:27.8439853Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-359522e7\-fbee\-4047\-84b9\-fe959c64280f\.config
2026-12-12T22:35:27.8462302Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:27.8636100Z Removing credentials config '/home/runner/work/_temp/git-credentials-359522e7-fbee-4047-84b9-fe959c64280f.config'
2026-12-12T22:35:27.8741418Z Cleaning up orphan processes
```

## job docs — success
```
﻿2026-12-12T22:35:14.1329429Z Current runner version: '2.338.2'
2026-12-12T22:35:14.1356596Z ##[group]Runner Image Provisioner
2026-12-12T22:35:14.1357482Z Hosted Compute Agent
2026-12-12T22:35:14.1358114Z Version: 20261111.635
2026-12-12T22:35:14.1358730Z Commit: b8a594ea514ff44cadb5342986c68b1eac6e22ed
2026-12-12T22:35:14.1359490Z Build Date: 2026-11-11T01:49:01Z
2026-12-12T22:35:14.1360302Z Worker ID: {23203903-2f1b-459a-a545-e34244502b30}
2026-12-12T22:35:14.1361024Z Region: eastus2
2026-12-12T22:35:14.1361577Z Cloud: Azure
2026-12-12T22:35:14.1362267Z ##[endgroup]
2026-12-12T22:35:14.1363884Z ##[group]Operating System
2026-12-12T22:35:14.1364550Z Ubuntu
2026-12-12T22:35:14.1365079Z 26.04.1
2026-12-12T22:35:14.1365585Z LTS
2026-12-12T22:35:14.1366097Z ##[endgroup]
2026-12-12T22:35:14.1366626Z ##[group]Runner Image
2026-12-12T22:35:14.1367270Z Image: ubuntu-26.04
2026-12-12T22:35:14.1367903Z Version: 20261129.15.1
2026-12-12T22:35:14.1369146Z Included Software: https://github.com/actions/runner-images/blob/ubuntu26/20261129.15/images/ubuntu/Ubuntu2604-Readme.md
2026-12-12T22:35:14.1370583Z Image Release: https://github.com/actions/runner-images/releases/tag/ubuntu26%2F20261129.15
2026-12-12T22:35:14.1371560Z ##[endgroup]
2026-12-12T22:35:14.1373115Z ##[group]GITHUB_TOKEN Permissions
2026-12-12T22:35:14.1375532Z Actions: read
2026-12-12T22:35:14.1376098Z Contents: write
2026-12-12T22:35:14.1376660Z Metadata: read
2026-12-12T22:35:14.1377308Z PullRequests: write
2026-12-12T22:35:14.1377865Z ##[endgroup]
2026-12-12T22:35:14.1379873Z Secret source: Actions
2026-12-12T22:35:14.1380815Z Cache mode: write
2026-12-12T22:35:14.1381852Z Prepare workflow directory
2026-12-12T22:35:14.1755315Z Prepare all required actions
2026-12-12T22:35:14.1804307Z Getting action download info
2026-12-12T22:35:14.4451722Z Download action repository 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1' (SHA:3d3c42e5aac5ba805825da76410c181273ba90b1)
2026-12-12T22:35:14.5331556Z Download action repository 'Swatinem/rust-cache@eedcf2fb1c22f010a0eb66b92f378c110977f266' (SHA:eedcf2fb1c22f010a0eb66b92f378c110977f266)
2026-12-12T22:35:14.9536099Z Complete job name: docs
2026-12-12T22:35:15.0335486Z ##[group]Run actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
2026-12-12T22:35:15.0336561Z with:
2026-12-12T22:35:15.0337142Z   repository: chussenot/stexo
2026-12-12T22:35:15.0341308Z   token: ***
2026-12-12T22:35:15.0341794Z   ssh-strict: true
2026-12-12T22:35:15.0342552Z   ssh-user: git
2026-12-12T22:35:15.0343116Z   persist-credentials: true
2026-12-12T22:35:15.0343744Z   clean: true
2026-12-12T22:35:15.0344272Z   sparse-checkout-cone-mode: true
2026-12-12T22:35:15.0344844Z   fetch-depth: 1
2026-12-12T22:35:15.0345391Z   fetch-tags: false
2026-12-12T22:35:15.0345937Z   show-progress: true
2026-12-12T22:35:15.0346460Z   lfs: false
2026-12-12T22:35:15.0346954Z   submodules: false
2026-12-12T22:35:15.0347475Z   set-safe-directory: true
2026-12-12T22:35:15.0348074Z   allow-unsafe-pr-checkout: false
2026-12-12T22:35:15.0348861Z env:
2026-12-12T22:35:15.0349389Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:15.0349971Z ##[endgroup]
2026-12-12T22:35:15.3025684Z Syncing repository: chussenot/stexo
2026-12-12T22:35:15.3028238Z ##[group]Getting Git version info
2026-12-12T22:35:15.3029201Z Working directory is '/home/runner/work/stexo/stexo'
2026-12-12T22:35:15.3030577Z [command]/usr/bin/git version
2026-12-12T22:35:15.3031326Z git version 2.56.1
2026-12-12T22:35:15.3048858Z ##[endgroup]
2026-12-12T22:35:15.3063835Z Temporarily overriding HOME='/home/runner/work/_temp/bf077b86-ee96-40d2-a3c5-7a88d04a599e' before making global git config changes
2026-12-12T22:35:15.3065881Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:15.3073259Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:15.3128951Z Deleting the contents of '/home/runner/work/stexo/stexo'
2026-12-12T22:35:15.3133497Z ##[group]Determining repository object format
2026-12-12T22:35:15.3134804Z ##[endgroup]
2026-12-12T22:35:15.3136164Z ##[group]Initializing the repository
2026-12-12T22:35:15.3138821Z [command]/usr/bin/git init /home/runner/work/stexo/stexo
2026-12-12T22:35:15.3229421Z hint: Using 'master' as the name for the initial branch. This default branch name
2026-12-12T22:35:15.3231271Z hint: will change to "main" in Git 3.0. To configure the initial branch name
2026-12-12T22:35:15.3232413Z hint: to use in all of your new repositories, which will suppress this warning,
2026-12-12T22:35:15.3233137Z hint: call:
2026-12-12T22:35:15.3233526Z hint:
2026-12-12T22:35:15.3234020Z hint: 	git config --global init.defaultBranch <name>
2026-12-12T22:35:15.3234581Z hint:
2026-12-12T22:35:15.3235121Z hint: Names commonly chosen instead of 'master' are 'main', 'trunk' and
2026-12-12T22:35:15.3235980Z hint: 'development'. The just-created branch can be renamed via this command:
2026-12-12T22:35:15.3236667Z hint:
2026-12-12T22:35:15.3237060Z hint: 	git branch -m <name>
2026-12-12T22:35:15.3237500Z hint:
2026-12-12T22:35:15.3238079Z hint: Disable this message with "git config set advice.defaultBranchName false"
2026-12-12T22:35:15.3248384Z Initialized empty Git repository in /home/runner/work/stexo/stexo/.git/
2026-12-12T22:35:15.3265066Z [command]/usr/bin/git remote add origin https://github.com/chussenot/stexo
2026-12-12T22:35:15.3323860Z ##[endgroup]
2026-12-12T22:35:15.3325018Z ##[group]Disabling automatic garbage collection
2026-12-12T22:35:15.3326096Z [command]/usr/bin/git config --local gc.auto 0
2026-12-12T22:35:15.3369832Z ##[endgroup]
2026-12-12T22:35:15.3371298Z ##[group]Setting up auth
2026-12-12T22:35:15.3372231Z Removing SSH command configuration
2026-12-12T22:35:15.3373354Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:15.3393967Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:15.3838660Z Removing HTTP extra header
2026-12-12T22:35:15.3842898Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:15.3880055Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:15.4123447Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:15.4128079Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:15.4157071Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:15.4378580Z [command]/usr/bin/git config --file /home/runner/work/_temp/git-credentials-7432cae6-6cac-496e-84d2-787504ab7c47.config http.https://github.com/.extraheader AUTHORIZATION: basic ***
2026-12-12T22:35:15.4412360Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git.path /home/runner/work/_temp/git-credentials-7432cae6-6cac-496e-84d2-787504ab7c47.config
2026-12-12T22:35:15.4440791Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path /home/runner/work/_temp/git-credentials-7432cae6-6cac-496e-84d2-787504ab7c47.config
2026-12-12T22:35:15.4472776Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git.path /github/runner_temp/git-credentials-7432cae6-6cac-496e-84d2-787504ab7c47.config
2026-12-12T22:35:15.4500813Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git/worktrees/*.path /github/runner_temp/git-credentials-7432cae6-6cac-496e-84d2-787504ab7c47.config
2026-12-12T22:35:15.4527581Z ##[endgroup]
2026-12-12T22:35:15.4528382Z ##[group]Fetching the repository
2026-12-12T22:35:15.4533503Z [command]/usr/bin/git -c protocol.version=2 fetch --no-tags --prune --no-recurse-submodules --depth=1 origin +3c90138d466d43fb80bef36f70b36068a719b549:refs/remotes/pull/1/merge
2026-12-12T22:35:15.6814662Z From https://github.com/chussenot/stexo
2026-12-12T22:35:15.6817040Z  * [new ref]         3c90138d466d43fb80bef36f70b36068a719b549 -> pull/1/merge
2026-12-12T22:35:15.6821655Z ##[endgroup]
2026-12-12T22:35:15.6823549Z ##[group]Determining the checkout info
2026-12-12T22:35:15.6825636Z ##[endgroup]
2026-12-12T22:35:15.6826896Z [command]/usr/bin/git sparse-checkout disable
2026-12-12T22:35:15.6883780Z [command]/usr/bin/git config --local --unset-all extensions.worktreeConfig
2026-12-12T22:35:15.6914711Z ##[group]Checking out the ref
2026-12-12T22:35:15.6916929Z [command]/usr/bin/git checkout --progress --force refs/remotes/pull/1/merge
2026-12-12T22:35:15.6985646Z Note: switching to 'refs/remotes/pull/1/merge'.
2026-12-12T22:35:15.6986982Z 
2026-12-12T22:35:15.6987755Z You are in 'detached HEAD' state. You can look around, make experimental
2026-12-12T22:35:15.6990046Z changes and commit them, and you can discard any commits you make in this
2026-12-12T22:35:15.6993119Z state without impacting any branches by switching back to a branch.
2026-12-12T22:35:15.6994931Z 
2026-12-12T22:35:15.6996184Z If you want to create a new branch to retain commits you create, you may
2026-12-12T22:35:15.6998980Z do so (now or later) by using -c with the switch command. Example:
2026-12-12T22:35:15.7000837Z 
2026-12-12T22:35:15.7001551Z   git switch -c <new-branch-name>
2026-12-12T22:35:15.7002892Z 
2026-12-12T22:35:15.7003532Z Or undo this operation with:
2026-12-12T22:35:15.7004549Z 
2026-12-12T22:35:15.7005158Z   git switch -
2026-12-12T22:35:15.7005952Z 
2026-12-12T22:35:15.7007878Z Turn off this advice by setting config variable advice.detachedHead to false
2026-12-12T22:35:15.7009291Z 
2026-12-12T22:35:15.7010877Z HEAD is now at 3c90138 Merge 005eaaa78ee98b1b2f61b6ff58d7e5bf09fdff3d into efb028265bf102cbc0c0bd80bf1f40524b574d96
2026-12-12T22:35:15.7016724Z ##[endgroup]
2026-12-12T22:35:15.7044396Z [command]/usr/bin/git log -1 --format=%H
2026-12-12T22:35:15.7066562Z 3c90138d466d43fb80bef36f70b36068a719b549
2026-12-12T22:35:15.7442395Z ##[group]Run Swatinem/rust-cache@eedcf2fb1c22f010a0eb66b92f378c110977f266
2026-12-12T22:35:15.7444066Z with:
2026-12-12T22:35:15.7444896Z   prefix-key: v0-rust
2026-12-12T22:35:15.7445838Z   add-job-id-key: true
2026-12-12T22:35:15.7446844Z   add-rust-environment-hash-key: true
2026-12-12T22:35:15.7448020Z   cache-targets: true
2026-12-12T22:35:15.7448959Z   cache-all-crates: false
2026-12-12T22:35:15.7450009Z   cache-workspace-crates: false
2026-12-12T22:35:15.7451061Z   save-if: true
2026-12-12T22:35:15.7451948Z   cache-provider: github
2026-12-12T22:35:15.7453400Z   cache-bin: true
2026-12-12T22:35:15.7454621Z   lookup-only: false
2026-12-12T22:35:15.7455561Z   cmd-format: {0}
2026-12-12T22:35:15.7456392Z env:
2026-12-12T22:35:15.7457195Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:15.7458148Z ##[endgroup]
2026-12-12T22:35:16.2247054Z ##[group]Cache Configuration
2026-12-12T22:35:16.2248020Z Cache Provider:
2026-12-12T22:35:16.2248715Z     github
2026-12-12T22:35:16.2249530Z Workspaces:
2026-12-12T22:35:16.2249999Z     /home/runner/work/stexo/stexo
2026-12-12T22:35:16.2250623Z Cache Paths:
2026-12-12T22:35:16.2251205Z     /home/runner/.cargo/bin
2026-12-12T22:35:16.2251998Z     /home/runner/.cargo/.crates.toml
2026-12-12T22:35:16.2252993Z     /home/runner/.cargo/.crates2.json
2026-12-12T22:35:16.2253702Z     /home/runner/.cargo/registry
2026-12-12T22:35:16.2254408Z     /home/runner/.cargo/git
2026-12-12T22:35:16.2255074Z     /home/runner/work/stexo/stexo/target
2026-12-12T22:35:16.2255698Z Restore Key:
2026-12-12T22:35:16.2256450Z     v0-rust-docs-Linux-x64-384145ca
2026-12-12T22:35:16.2257177Z Cache Key:
2026-12-12T22:35:16.2257861Z     v0-rust-docs-Linux-x64-384145ca-db269fe2
2026-12-12T22:35:16.2258675Z .. Prefix:
2026-12-12T22:35:16.2259599Z   - v0-rust-docs-Linux-x64
2026-12-12T22:35:16.2260316Z .. Environment considered:
2026-12-12T22:35:16.2260936Z   - Rust Versions:
2026-12-12T22:35:16.2261968Z     - 1.100.1 x86_64-unknown-linux-gnu 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf
2026-12-12T22:35:16.2263518Z   - CARGO_INCREMENTAL
2026-12-12T22:35:16.2264288Z   - CARGO_TERM_COLOR
2026-12-12T22:35:16.2265382Z .. Lockfiles considered:
2026-12-12T22:35:16.2266184Z   - /home/runner/work/stexo/stexo/Cargo.toml
2026-12-12T22:35:16.2267591Z ##[endgroup]
2026-12-12T22:35:16.2267977Z 
2026-12-12T22:35:16.2268234Z ... Restoring cache ...
2026-12-12T22:35:16.3095515Z Cache hit for: v0-rust-docs-Linux-x64-384145ca-db269fe2
2026-12-12T22:35:16.6884841Z Received 45196212 of 45196212 (100.0%), 136.8 MBs/sec
2026-12-12T22:35:16.6885445Z Cache Size: ~43 MB (45196212 B)
2026-12-12T22:35:16.6911814Z [command]/usr/bin/tar -xf /home/runner/work/_temp/33ec68e5-ddf8-40ca-84cc-0d59ed1e08eb/cache.tzst -P -C /home/runner/work/stexo/stexo --use-compress-program unzstd
2026-12-12T22:35:16.9507236Z Cache restored successfully
2026-12-12T22:35:16.9525522Z Restored from cache key "v0-rust-docs-Linux-x64-384145ca-db269fe2" full match: true.
2026-12-12T22:35:16.9685222Z ##[group]Run cargo build
2026-12-12T22:35:16.9685650Z [36;1mcargo build[0m
2026-12-12T22:35:16.9712012Z shell: /usr/bin/bash -e {0}
2026-12-12T22:35:16.9712506Z env:
2026-12-12T22:35:16.9712746Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:16.9712999Z   CACHE_ON_FAILURE: false
2026-12-12T22:35:16.9713242Z   CARGO_INCREMENTAL: 0
2026-12-12T22:35:16.9713473Z ##[endgroup]
2026-12-12T22:35:17.0401926Z [1m[92m    Updating[0m crates.io index
2026-12-12T22:35:17.2233112Z [1m[92m     Locking[0m 68 packages to highest compatible versions
2026-12-12T22:35:17.3573973Z [1m[92m   Compiling[0m stexo v0.1.0 (/home/runner/work/stexo/stexo)
2026-12-12T22:35:18.3145039Z [1m[33mwarning[0m[1m: field `description` is never read[0m
2026-12-12T22:35:18.3145688Z   [1m[94m--> [0msrc/definition/loader.rs:22:9
2026-12-12T22:35:18.3146129Z    [1m[94m|[0m
2026-12-12T22:35:18.3146851Z [1m[94m18[0m [1m[94m|[0m pub struct FactoryYaml {
2026-12-12T22:35:18.3147595Z    [1m[94m|[0m            [1m[94m-----------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:18.3148160Z [1m[94m...[0m
2026-12-12T22:35:18.3148632Z [1m[94m22[0m [1m[94m|[0m     pub description: Option<String>,
2026-12-12T22:35:18.3149225Z    [1m[94m|[0m         [1m[33m^^^^^^^^^^^[0m
2026-12-12T22:35:18.3149784Z    [1m[94m|[0m
2026-12-12T22:35:18.3150806Z    [1m[94m= [0m[1mnote[0m: `FactoryYaml` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:18.3151932Z    [1m[94m= [0m[1mnote[0m: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default
2026-12-12T22:35:18.3152576Z 
2026-12-12T22:35:18.3152858Z [1m[33mwarning[0m[1m: field `start` is never read[0m
2026-12-12T22:35:18.3153396Z   [1m[94m--> [0msrc/definition/loader.rs:53:9
2026-12-12T22:35:18.3153839Z    [1m[94m|[0m
2026-12-12T22:35:18.3154259Z [1m[94m49[0m [1m[94m|[0m pub struct Blueprint {
2026-12-12T22:35:18.3154925Z    [1m[94m|[0m            [1m[94m---------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:18.3155487Z [1m[94m...[0m
2026-12-12T22:35:18.3155941Z [1m[94m53[0m [1m[94m|[0m     pub start: Option<Start>,
2026-12-12T22:35:18.3156481Z    [1m[94m|[0m         [1m[33m^^^^^[0m
2026-12-12T22:35:18.3156917Z    [1m[94m|[0m
2026-12-12T22:35:18.3157775Z    [1m[94m= [0m[1mnote[0m: `Blueprint` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:18.3158466Z 
2026-12-12T22:35:18.3158717Z [1m[33mwarning[0m[1m: field `to` is never read[0m
2026-12-12T22:35:18.3159314Z   [1m[94m--> [0msrc/definition/loader.rs:60:9
2026-12-12T22:35:18.3159850Z    [1m[94m|[0m
2026-12-12T22:35:18.3160241Z [1m[94m59[0m [1m[94m|[0m pub struct Start {
2026-12-12T22:35:18.3160843Z    [1m[94m|[0m            [1m[94m-----[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:18.3161464Z [1m[94m60[0m [1m[94m|[0m     pub to: String,
2026-12-12T22:35:18.3161971Z    [1m[94m|[0m         [1m[33m^^[0m
2026-12-12T22:35:18.3162884Z    [1m[94m|[0m
2026-12-12T22:35:18.3163720Z    [1m[94m= [0m[1mnote[0m: `Start` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:18.3164379Z 
2026-12-12T22:35:18.3164674Z [1m[33mwarning[0m[1m: field `description` is never read[0m
2026-12-12T22:35:18.3165254Z   [1m[94m--> [0msrc/definition/loader.rs:94:9
2026-12-12T22:35:18.3165727Z    [1m[94m|[0m
2026-12-12T22:35:18.3166159Z [1m[94m92[0m [1m[94m|[0m pub struct WorkerFrontmatter {
2026-12-12T22:35:18.3166846Z    [1m[94m|[0m            [1m[94m-----------------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:18.3167476Z [1m[94m93[0m [1m[94m|[0m     #[serde(default)]
2026-12-12T22:35:18.3168123Z [1m[94m94[0m [1m[94m|[0m     pub description: Option<String>,
2026-12-12T22:35:18.3168730Z    [1m[94m|[0m         [1m[33m^^^^^^^^^^^[0m
2026-12-12T22:35:18.3169404Z    [1m[94m|[0m
2026-12-12T22:35:18.3170299Z    [1m[94m= [0m[1mnote[0m: `WorkerFrontmatter` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:18.3171029Z 
2026-12-12T22:35:18.3171344Z [1m[33mwarning[0m[1m: field `plan_json` is never read[0m
2026-12-12T22:35:18.3171949Z   [1m[94m--> [0msrc/execution/workspace.rs:25:9
2026-12-12T22:35:18.3172761Z    [1m[94m|[0m
2026-12-12T22:35:18.3173188Z [1m[94m22[0m [1m[94m|[0m pub struct Workspace {
2026-12-12T22:35:18.3173791Z    [1m[94m|[0m            [1m[94m---------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:18.3174314Z [1m[94m...[0m
2026-12-12T22:35:18.3174738Z [1m[94m25[0m [1m[94m|[0m     pub plan_json: PathBuf,
2026-12-12T22:35:18.3175269Z    [1m[94m|[0m         [1m[33m^^^^^^^^^[0m
2026-12-12T22:35:18.3175544Z 
2026-12-12T22:35:18.8504842Z [1m[33mwarning[0m: `stexo` (bin "stexo") generated 5 warnings
2026-12-12T22:35:18.8510123Z [1m[92m    Finished[0m `dev` profile [unoptimized + debuginfo] target(s) in 1.86s
2026-12-12T22:35:18.8748461Z ##[group]Run bash scripts/check-docs.sh
2026-12-12T22:35:18.8748830Z [36;1mbash scripts/check-docs.sh[0m
2026-12-12T22:35:18.8771973Z shell: /usr/bin/bash -e {0}
2026-12-12T22:35:18.8772453Z env:
2026-12-12T22:35:18.8772672Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:18.8772923Z   CACHE_ON_FAILURE: false
2026-12-12T22:35:18.8773173Z   CARGO_INCREMENTAL: 0
2026-12-12T22:35:18.8773402Z ##[endgroup]
2026-12-12T22:35:18.8875439Z commands and flags
2026-12-12T22:35:18.9766554Z links and anchors
2026-12-12T22:35:18.9859487Z docs: the CLI reference matches the binary, and every link resolves
2026-12-12T22:35:18.9996175Z Post job cleanup.
2026-12-12T22:35:19.1166270Z Cache up-to-date.
2026-12-12T22:35:19.1378176Z Post job cleanup.
2026-12-12T22:35:19.2293984Z [command]/usr/bin/git version
2026-12-12T22:35:19.2335728Z git version 2.56.1
2026-12-12T22:35:19.2369994Z Temporarily overriding HOME='/home/runner/work/_temp/29807f84-5cc4-411d-854f-261b8c64fe2f' before making global git config changes
2026-12-12T22:35:19.2371367Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:19.2376610Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:19.2410498Z Removing SSH command configuration
2026-12-12T22:35:19.2417414Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:19.2452702Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:19.2771856Z Removing HTTP extra header
2026-12-12T22:35:19.2773502Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:19.2811974Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:19.3080544Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:19.3089804Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:19.3127067Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:19.3129778Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:19.3130770Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:19.3131578Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:19.3133953Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:19.3151021Z /home/runner/work/_temp/git-credentials-7432cae6-6cac-496e-84d2-787504ab7c47.config
2026-12-12T22:35:19.3159454Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-7432cae6\-6cac\-496e\-84d2\-787504ab7c47\.config
2026-12-12T22:35:19.3202214Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:19.3222496Z /home/runner/work/_temp/git-credentials-7432cae6-6cac-496e-84d2-787504ab7c47.config
2026-12-12T22:35:19.3230423Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-7432cae6\-6cac\-496e\-84d2\-787504ab7c47\.config
2026-12-12T22:35:19.3261804Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:19.3281559Z /github/runner_temp/git-credentials-7432cae6-6cac-496e-84d2-787504ab7c47.config
2026-12-12T22:35:19.3289292Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-7432cae6\-6cac\-496e\-84d2\-787504ab7c47\.config
2026-12-12T22:35:19.3319864Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:19.3339067Z /github/runner_temp/git-credentials-7432cae6-6cac-496e-84d2-787504ab7c47.config
2026-12-12T22:35:19.3345554Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-7432cae6\-6cac\-496e\-84d2\-787504ab7c47\.config
2026-12-12T22:35:19.3375814Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:19.3597973Z Removing credentials config '/home/runner/work/_temp/git-credentials-7432cae6-6cac-496e-84d2-787504ab7c47.config'
2026-12-12T22:35:19.3740023Z Cleaning up orphan processes
```

## job clippy — failure
```
﻿2026-12-12T22:35:14.7556157Z Current runner version: '2.338.2'
2026-12-12T22:35:14.7577259Z ##[group]Runner Image Provisioner
2026-12-12T22:35:14.7578026Z Hosted Compute Agent
2026-12-12T22:35:14.7578516Z Version: 20261111.635
2026-12-12T22:35:14.7579024Z Commit: b8a594ea514ff44cadb5342986c68b1eac6e22ed
2026-12-12T22:35:14.7579713Z Build Date: 2026-11-11T01:49:01Z
2026-12-12T22:35:14.7580322Z Worker ID: {5bbba4f5-3fb4-491c-a7db-6ac0de989082}
2026-12-12T22:35:14.7581236Z Region: westus2
2026-12-12T22:35:14.7581714Z Cloud: Azure
2026-12-12T22:35:14.7582160Z ##[endgroup]
2026-12-12T22:35:14.7583428Z ##[group]Operating System
2026-12-12T22:35:14.7583945Z Ubuntu
2026-12-12T22:35:14.7584422Z 26.04.1
2026-12-12T22:35:14.7584866Z LTS
2026-12-12T22:35:14.7585301Z ##[endgroup]
2026-12-12T22:35:14.7585819Z ##[group]Runner Image
2026-12-12T22:35:14.7586319Z Image: ubuntu-26.04
2026-12-12T22:35:14.7586771Z Version: 20261129.15.1
2026-12-12T22:35:14.7587885Z Included Software: https://github.com/actions/runner-images/blob/ubuntu26/20261129.15/images/ubuntu/Ubuntu2604-Readme.md
2026-12-12T22:35:14.7589152Z Image Release: https://github.com/actions/runner-images/releases/tag/ubuntu26%2F20261129.15
2026-12-12T22:35:14.7589921Z ##[endgroup]
2026-12-12T22:35:14.7591249Z ##[group]GITHUB_TOKEN Permissions
2026-12-12T22:35:14.7592765Z Actions: read
2026-12-12T22:35:14.7593383Z Contents: write
2026-12-12T22:35:14.7593980Z Metadata: read
2026-12-12T22:35:14.7594460Z PullRequests: write
2026-12-12T22:35:14.7594987Z ##[endgroup]
2026-12-12T22:35:14.7596684Z Secret source: Actions
2026-12-12T22:35:14.7597545Z Cache mode: write
2026-12-12T22:35:14.7598121Z Prepare workflow directory
2026-12-12T22:35:14.7900174Z Prepare all required actions
2026-12-12T22:35:14.7938357Z Getting action download info
2026-12-12T22:35:15.1998350Z Download action repository 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1' (SHA:3d3c42e5aac5ba805825da76410c181273ba90b1)
2026-12-12T22:35:15.2801757Z Download action repository 'Swatinem/rust-cache@eedcf2fb1c22f010a0eb66b92f378c110977f266' (SHA:eedcf2fb1c22f010a0eb66b92f378c110977f266)
2026-12-12T22:35:15.6171972Z Complete job name: clippy
2026-12-12T22:35:15.6880812Z ##[group]Run actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
2026-12-12T22:35:15.6881736Z with:
2026-12-12T22:35:15.6882131Z   repository: chussenot/stexo
2026-12-12T22:35:15.6885297Z   token: ***
2026-12-12T22:35:15.6885684Z   ssh-strict: true
2026-12-12T22:35:15.6886080Z   ssh-user: git
2026-12-12T22:35:15.6886477Z   persist-credentials: true
2026-12-12T22:35:15.6886909Z   clean: true
2026-12-12T22:35:15.6887300Z   sparse-checkout-cone-mode: true
2026-12-12T22:35:15.6887757Z   fetch-depth: 1
2026-12-12T22:35:15.6888152Z   fetch-tags: false
2026-12-12T22:35:15.6888543Z   show-progress: true
2026-12-12T22:35:15.6888952Z   lfs: false
2026-12-12T22:35:15.6889320Z   submodules: false
2026-12-12T22:35:15.6889719Z   set-safe-directory: true
2026-12-12T22:35:15.6890160Z   allow-unsafe-pr-checkout: false
2026-12-12T22:35:15.6890883Z env:
2026-12-12T22:35:15.6891255Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:15.6891700Z ##[endgroup]
2026-12-12T22:35:15.9164534Z Syncing repository: chussenot/stexo
2026-12-12T22:35:15.9166565Z ##[group]Getting Git version info
2026-12-12T22:35:15.9167242Z Working directory is '/home/runner/work/stexo/stexo'
2026-12-12T22:35:15.9168588Z [command]/usr/bin/git version
2026-12-12T22:35:15.9169103Z git version 2.56.1
2026-12-12T22:35:15.9179693Z ##[endgroup]
2026-12-12T22:35:15.9188813Z Temporarily overriding HOME='/home/runner/work/_temp/1d1552a8-278e-4b25-97bb-fccfec0a375c' before making global git config changes
2026-12-12T22:35:15.9190341Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:15.9194303Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:15.9261467Z Deleting the contents of '/home/runner/work/stexo/stexo'
2026-12-12T22:35:15.9264883Z ##[group]Determining repository object format
2026-12-12T22:35:15.9266484Z ##[endgroup]
2026-12-12T22:35:15.9268104Z ##[group]Initializing the repository
2026-12-12T22:35:15.9269569Z [command]/usr/bin/git init /home/runner/work/stexo/stexo
2026-12-12T22:35:15.9348452Z hint: Using 'master' as the name for the initial branch. This default branch name
2026-12-12T22:35:15.9350173Z hint: will change to "main" in Git 3.0. To configure the initial branch name
2026-12-12T22:35:15.9351871Z hint: to use in all of your new repositories, which will suppress this warning,
2026-12-12T22:35:15.9353419Z hint: call:
2026-12-12T22:35:15.9354225Z hint:
2026-12-12T22:35:15.9355251Z hint: 	git config --global init.defaultBranch <name>
2026-12-12T22:35:15.9356382Z hint:
2026-12-12T22:35:15.9357425Z hint: Names commonly chosen instead of 'master' are 'main', 'trunk' and
2026-12-12T22:35:15.9358956Z hint: 'development'. The just-created branch can be renamed via this command:
2026-12-12T22:35:15.9360230Z hint:
2026-12-12T22:35:15.9361189Z hint: 	git branch -m <name>
2026-12-12T22:35:15.9362112Z hint:
2026-12-12T22:35:15.9363282Z hint: Disable this message with "git config set advice.defaultBranchName false"
2026-12-12T22:35:15.9365104Z Initialized empty Git repository in /home/runner/work/stexo/stexo/.git/
2026-12-12T22:35:15.9367728Z [command]/usr/bin/git remote add origin https://github.com/chussenot/stexo
2026-12-12T22:35:15.9411029Z ##[endgroup]
2026-12-12T22:35:15.9412165Z ##[group]Disabling automatic garbage collection
2026-12-12T22:35:15.9414115Z [command]/usr/bin/git config --local gc.auto 0
2026-12-12T22:35:15.9447241Z ##[endgroup]
2026-12-12T22:35:15.9448657Z ##[group]Setting up auth
2026-12-12T22:35:15.9449417Z Removing SSH command configuration
2026-12-12T22:35:15.9454303Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:15.9489708Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:16.0133039Z Removing HTTP extra header
2026-12-12T22:35:16.0137629Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:16.0166484Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:16.0398471Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:16.0402951Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:16.0430843Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:16.0670105Z [command]/usr/bin/git config --file /home/runner/work/_temp/git-credentials-71026f6e-9612-4de9-8ad8-a05295c309cb.config http.https://github.com/.extraheader AUTHORIZATION: basic ***
2026-12-12T22:35:16.0704919Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git.path /home/runner/work/_temp/git-credentials-71026f6e-9612-4de9-8ad8-a05295c309cb.config
2026-12-12T22:35:16.0734619Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path /home/runner/work/_temp/git-credentials-71026f6e-9612-4de9-8ad8-a05295c309cb.config
2026-12-12T22:35:16.0765735Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git.path /github/runner_temp/git-credentials-71026f6e-9612-4de9-8ad8-a05295c309cb.config
2026-12-12T22:35:16.0836965Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git/worktrees/*.path /github/runner_temp/git-credentials-71026f6e-9612-4de9-8ad8-a05295c309cb.config
2026-12-12T22:35:16.0864476Z ##[endgroup]
2026-12-12T22:35:16.0865249Z ##[group]Fetching the repository
2026-12-12T22:35:16.0870593Z [command]/usr/bin/git -c protocol.version=2 fetch --no-tags --prune --no-recurse-submodules --depth=1 origin +3c90138d466d43fb80bef36f70b36068a719b549:refs/remotes/pull/1/merge
2026-12-12T22:35:16.3897784Z From https://github.com/chussenot/stexo
2026-12-12T22:35:16.3898915Z  * [new ref]         3c90138d466d43fb80bef36f70b36068a719b549 -> pull/1/merge
2026-12-12T22:35:16.3910943Z ##[endgroup]
2026-12-12T22:35:16.3912162Z ##[group]Determining the checkout info
2026-12-12T22:35:16.3913353Z ##[endgroup]
2026-12-12T22:35:16.3914156Z [command]/usr/bin/git sparse-checkout disable
2026-12-12T22:35:16.3960213Z [command]/usr/bin/git config --local --unset-all extensions.worktreeConfig
2026-12-12T22:35:16.3990123Z ##[group]Checking out the ref
2026-12-12T22:35:16.3994004Z [command]/usr/bin/git checkout --progress --force refs/remotes/pull/1/merge
2026-12-12T22:35:16.4071495Z Note: switching to 'refs/remotes/pull/1/merge'.
2026-12-12T22:35:16.4072258Z 
2026-12-12T22:35:16.4073250Z You are in 'detached HEAD' state. You can look around, make experimental
2026-12-12T22:35:16.4074707Z changes and commit them, and you can discard any commits you make in this
2026-12-12T22:35:16.4076233Z state without impacting any branches by switching back to a branch.
2026-12-12T22:35:16.4077256Z 
2026-12-12T22:35:16.4078437Z If you want to create a new branch to retain commits you create, you may
2026-12-12T22:35:16.4080033Z do so (now or later) by using -c with the switch command. Example:
2026-12-12T22:35:16.4081194Z 
2026-12-12T22:35:16.4081637Z   git switch -c <new-branch-name>
2026-12-12T22:35:16.4082295Z 
2026-12-12T22:35:16.4082722Z Or undo this operation with:
2026-12-12T22:35:16.4083392Z 
2026-12-12T22:35:16.4083849Z   git switch -
2026-12-12T22:35:16.4084481Z 
2026-12-12T22:35:16.4085564Z Turn off this advice by setting config variable advice.detachedHead to false
2026-12-12T22:35:16.4086804Z 
2026-12-12T22:35:16.4088243Z HEAD is now at 3c90138 Merge 005eaaa78ee98b1b2f61b6ff58d7e5bf09fdff3d into efb028265bf102cbc0c0bd80bf1f40524b574d96
2026-12-12T22:35:16.4092340Z ##[endgroup]
2026-12-12T22:35:16.4220341Z [command]/usr/bin/git log -1 --format=%H
2026-12-12T22:35:16.4245263Z 3c90138d466d43fb80bef36f70b36068a719b549
2026-12-12T22:35:16.4604148Z ##[group]Run Swatinem/rust-cache@eedcf2fb1c22f010a0eb66b92f378c110977f266
2026-12-12T22:35:16.4605160Z with:
2026-12-12T22:35:16.4605563Z   prefix-key: v0-rust
2026-12-12T22:35:16.4606053Z   add-job-id-key: true
2026-12-12T22:35:16.4606601Z   add-rust-environment-hash-key: true
2026-12-12T22:35:16.4607251Z   cache-targets: true
2026-12-12T22:35:16.4607753Z   cache-all-crates: false
2026-12-12T22:35:16.4608320Z   cache-workspace-crates: false
2026-12-12T22:35:16.4608897Z   save-if: true
2026-12-12T22:35:16.4609350Z   cache-provider: github
2026-12-12T22:35:16.4609873Z   cache-bin: true
2026-12-12T22:35:16.4610335Z   lookup-only: false
2026-12-12T22:35:16.4611058Z   cmd-format: {0}
2026-12-12T22:35:16.4611504Z env:
2026-12-12T22:35:16.4611909Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:16.4612433Z ##[endgroup]
2026-12-12T22:35:16.9312377Z ##[group]Cache Configuration
2026-12-12T22:35:16.9313568Z Cache Provider:
2026-12-12T22:35:16.9314537Z     github
2026-12-12T22:35:16.9315425Z Workspaces:
2026-12-12T22:35:16.9316358Z     /home/runner/work/stexo/stexo
2026-12-12T22:35:16.9317531Z Cache Paths:
2026-12-12T22:35:16.9318401Z     /home/runner/.cargo/bin
2026-12-12T22:35:16.9319569Z     /home/runner/.cargo/.crates.toml
2026-12-12T22:35:16.9320980Z     /home/runner/.cargo/.crates2.json
2026-12-12T22:35:16.9322205Z     /home/runner/.cargo/registry
2026-12-12T22:35:16.9323495Z     /home/runner/.cargo/git
2026-12-12T22:35:16.9324800Z     /home/runner/work/stexo/stexo/target
2026-12-12T22:35:16.9326370Z Restore Key:
2026-12-12T22:35:16.9327693Z     v0-rust-clippy-Linux-x64-384145ca
2026-12-12T22:35:16.9329348Z Cache Key:
2026-12-12T22:35:16.9330955Z     v0-rust-clippy-Linux-x64-384145ca-db269fe2
2026-12-12T22:35:16.9332747Z .. Prefix:
2026-12-12T22:35:16.9334116Z   - v0-rust-clippy-Linux-x64
2026-12-12T22:35:16.9335591Z .. Environment considered:
2026-12-12T22:35:16.9336955Z   - Rust Versions:
2026-12-12T22:35:16.9338646Z     - 1.100.1 x86_64-unknown-linux-gnu 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf
2026-12-12T22:35:16.9341172Z   - CARGO_INCREMENTAL
2026-12-12T22:35:16.9342398Z   - CARGO_TERM_COLOR
2026-12-12T22:35:16.9343600Z .. Lockfiles considered:
2026-12-12T22:35:16.9344960Z   - /home/runner/work/stexo/stexo/Cargo.toml
2026-12-12T22:35:16.9347370Z ##[endgroup]
2026-12-12T22:35:16.9348018Z 
2026-12-12T22:35:16.9348443Z ... Restoring cache ...
2026-12-12T22:35:17.1578706Z No cache found.
2026-12-12T22:35:17.1749471Z ##[group]Run cargo clippy --all-targets -- -D warnings
2026-12-12T22:35:17.1751110Z [36;1mcargo clippy --all-targets -- -D warnings[0m
2026-12-12T22:35:17.1786826Z shell: /usr/bin/bash -e {0}
2026-12-12T22:35:17.1787743Z env:
2026-12-12T22:35:17.1788480Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:17.1789382Z   CACHE_ON_FAILURE: false
2026-12-12T22:35:17.1790242Z   CARGO_INCREMENTAL: 0
2026-12-12T22:35:17.1791242Z ##[endgroup]
2026-12-12T22:35:17.2844051Z [1m[92m    Updating[0m crates.io index
2026-12-12T22:35:17.4915287Z [1m[92m     Locking[0m 68 packages to highest compatible versions
2026-12-12T22:35:17.5024894Z [1m[92m Downloading[0m crates ...
2026-12-12T22:35:17.5882532Z [1m[92m  Downloaded[0m anstyle-query v1.1.6
2026-12-12T22:35:17.5895298Z [1m[92m  Downloaded[0m anstream v1.0.1
2026-12-12T22:35:17.5913641Z [1m[92m  Downloaded[0m anyhow v1.0.105
2026-12-12T22:35:17.5944419Z [1m[92m  Downloaded[0m anstyle v1.0.15
2026-12-12T22:35:17.5955267Z [1m[92m  Downloaded[0m anstyle-parse v1.0.1
2026-12-12T22:35:17.5967078Z [1m[92m  Downloaded[0m zmij v1.0.23
2026-12-12T22:35:17.5981511Z [1m[92m  Downloaded[0m equivalent v1.0.3
2026-12-12T22:35:17.5989298Z [1m[92m  Downloaded[0m proc-macro2 v1.0.107
2026-12-12T22:35:17.6013814Z [1m[92m  Downloaded[0m heck v0.5.0
2026-12-12T22:35:17.6024571Z [1m[92m  Downloaded[0m chrono v0.4.46
2026-12-12T22:35:17.6077404Z [1m[92m  Downloaded[0m strsim v0.11.1
2026-12-12T22:35:17.6087228Z [1m[92m  Downloaded[0m autocfg v1.5.1
2026-12-12T22:35:17.6103391Z [1m[92m  Downloaded[0m clap v4.6.10
2026-12-12T22:35:17.6192158Z [1m[92m  Downloaded[0m quote v1.0.47
2026-12-12T22:35:17.6207316Z [1m[92m  Downloaded[0m serde v1.0.230
2026-12-12T22:35:17.6235924Z [1m[92m  Downloaded[0m unicode-ident v1.0.27
2026-12-12T22:35:17.6256937Z [1m[92m  Downloaded[0m utf8parse v0.2.2
2026-12-12T22:35:17.6264227Z [1m[92m  Downloaded[0m colorchoice v1.0.6
2026-12-12T22:35:17.6271242Z [1m[92m  Downloaded[0m clap_lex v1.1.2
2026-12-12T22:35:17.6279244Z [1m[92m  Downloaded[0m is_terminal_polyfill v1.70.2
2026-12-12T22:35:17.6286206Z [1m[92m  Downloaded[0m itoa v1.0.19
2026-12-12T22:35:17.6297020Z [1m[92m  Downloaded[0m serde_core v1.0.230
2026-12-12T22:35:17.6318125Z [1m[92m  Downloaded[0m serde_derive v1.0.230
2026-12-12T22:35:17.6341472Z [1m[92m  Downloaded[0m serde_yaml v0.9.34+deprecated
2026-12-12T22:35:17.6367454Z [1m[92m  Downloaded[0m clap_derive v4.6.9
2026-12-12T22:35:17.6383865Z [1m[92m  Downloaded[0m iana-time-zone v0.1.65
2026-12-12T22:35:17.6405189Z [1m[92m  Downloaded[0m clap_complete v4.6.12
2026-12-12T22:35:17.6427777Z [1m[92m  Downloaded[0m unsafe-libyaml v0.2.11
2026-12-12T22:35:17.6452426Z [1m[92m  Downloaded[0m ryu v1.0.23
2026-12-12T22:35:17.6477476Z [1m[92m  Downloaded[0m clap_builder v4.6.10
2026-12-12T22:35:17.6527057Z [1m[92m  Downloaded[0m hashbrown v0.17.2
2026-12-12T22:35:17.6568838Z [1m[92m  Downloaded[0m memchr v2.8.4
2026-12-12T22:35:17.6613897Z [1m[92m  Downloaded[0m num-traits v0.2.19
2026-12-12T22:35:17.6633974Z [1m[92m  Downloaded[0m indexmap v2.15.0
2026-12-12T22:35:17.6667447Z [1m[92m  Downloaded[0m serde_json v1.0.157
2026-12-12T22:35:17.6726656Z [1m[92m  Downloaded[0m syn v3.0.10
2026-12-12T22:35:17.7219171Z [1m[92m   Compiling[0m proc-macro2 v1.0.107
2026-12-12T22:35:17.7221633Z [1m[92m   Compiling[0m quote v1.0.47
2026-12-12T22:35:17.7223785Z [1m[92m   Compiling[0m unicode-ident v1.0.27
2026-12-12T22:35:17.7225725Z [1m[92m   Compiling[0m autocfg v1.5.1
2026-12-12T22:35:18.0646832Z [1m[92m    Checking[0m utf8parse v0.2.2
2026-12-12T22:35:18.0953742Z [1m[92m   Compiling[0m serde_core v1.0.230
2026-12-12T22:35:18.3104916Z [1m[92m    Checking[0m anstyle-parse v1.0.1
2026-12-12T22:35:18.3129274Z [1m[92m    Checking[0m colorchoice v1.0.6
2026-12-12T22:35:18.3407450Z [1m[92m   Compiling[0m num-traits v0.2.19
2026-12-12T22:35:18.3444395Z [1m[92m    Checking[0m anstyle v1.0.15
2026-12-12T22:35:18.4036499Z [1m[92m    Checking[0m is_terminal_polyfill v1.70.2
2026-12-12T22:35:18.4376179Z [1m[92m    Checking[0m anstyle-query v1.1.6
2026-12-12T22:35:18.4691525Z [1m[92m    Checking[0m anstream v1.0.1
2026-12-12T22:35:18.6022420Z [1m[92m   Compiling[0m zmij v1.0.23
2026-12-12T22:35:18.7435740Z [1m[92m   Compiling[0m heck v0.5.0
2026-12-12T22:35:18.8562405Z [1m[92m    Checking[0m clap_lex v1.1.2
2026-12-12T22:35:19.0716836Z [1m[92m   Compiling[0m syn v3.0.10
2026-12-12T22:35:19.0753318Z [1m[92m   Compiling[0m iana-time-zone v0.1.65
2026-12-12T22:35:19.0965160Z [1m[92m   Compiling[0m serde v1.0.230
2026-12-12T22:35:19.2055507Z [1m[92m    Checking[0m strsim v0.11.1
2026-12-12T22:35:19.2692393Z [1m[92m   Compiling[0m chrono v0.4.46
2026-12-12T22:35:19.3069916Z [1m[92m    Checking[0m clap_builder v4.6.10
2026-12-12T22:35:20.0355700Z [1m[92m    Checking[0m itoa v1.0.19
2026-12-12T22:35:20.1152299Z [1m[92m    Checking[0m hashbrown v0.17.2
2026-12-12T22:35:20.4213445Z [1m[92m   Compiling[0m serde_json v1.0.157
2026-12-12T22:35:20.4942055Z [1m[92m    Checking[0m equivalent v1.0.3
2026-12-12T22:35:20.5121096Z [1m[92m   Compiling[0m anyhow v1.0.105
2026-12-12T22:35:20.5367159Z [1m[92m    Checking[0m indexmap v2.15.0
2026-12-12T22:35:20.5516206Z [1m[92m   Compiling[0m stexo v0.1.0 (/home/runner/work/stexo/stexo)
2026-12-12T22:35:21.0115962Z [1m[92m    Checking[0m ryu v1.0.23
2026-12-12T22:35:21.0672169Z [1m[92m    Checking[0m memchr v2.8.4
2026-12-12T22:35:21.0756348Z [1m[92m    Checking[0m unsafe-libyaml v0.2.11
2026-12-12T22:35:21.8024360Z [1m[92m   Compiling[0m serde_derive v1.0.230
2026-12-12T22:35:21.8055586Z [1m[92m   Compiling[0m clap_derive v4.6.9
2026-12-12T22:35:22.6140511Z [1m[92m    Checking[0m clap v4.6.10
2026-12-12T22:35:22.6334904Z [1m[92m    Checking[0m clap_complete v4.6.12
2026-12-12T22:35:23.3532173Z [1m[92m    Checking[0m serde_yaml v0.9.34+deprecated
2026-12-12T22:35:24.1359877Z [1m[91merror[0m[1m: field `description` is never read[0m
2026-12-12T22:35:24.1360375Z   [1m[94m--> [0msrc/definition/loader.rs:22:9
2026-12-12T22:35:24.1360926Z    [1m[94m|[0m
2026-12-12T22:35:24.1361464Z [1m[94m18[0m [1m[94m|[0m pub struct FactoryYaml {
2026-12-12T22:35:24.1361982Z    [1m[94m|[0m            [1m[94m-----------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:24.1362437Z [1m[94m...[0m
2026-12-12T22:35:24.1362854Z [1m[94m22[0m [1m[94m|[0m     pub description: Option<String>,
2026-12-12T22:35:24.1363329Z    [1m[94m|[0m         [1m[91m^^^^^^^^^^^[0m
2026-12-12T22:35:24.1363713Z    [1m[94m|[0m
2026-12-12T22:35:24.1364438Z    [1m[94m= [0m[1mnote[0m: `FactoryYaml` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:24.1365271Z    [1m[94m= [0m[1mnote[0m: `-D dead-code` implied by `-D warnings`
2026-12-12T22:35:24.1365980Z    [1m[94m= [0m[1mhelp[0m: to override `-D warnings` add `#[expect(dead_code)]` or `#[allow(dead_code)]`
2026-12-12T22:35:24.1366422Z 
2026-12-12T22:35:24.1366645Z [1m[91merror[0m[1m: field `start` is never read[0m
2026-12-12T22:35:24.1367079Z   [1m[94m--> [0msrc/definition/loader.rs:53:9
2026-12-12T22:35:24.1367431Z    [1m[94m|[0m
2026-12-12T22:35:24.1367777Z [1m[94m49[0m [1m[94m|[0m pub struct Blueprint {
2026-12-12T22:35:24.1368262Z    [1m[94m|[0m            [1m[94m---------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:24.1368661Z [1m[94m...[0m
2026-12-12T22:35:24.1369025Z [1m[94m53[0m [1m[94m|[0m     pub start: Option<Start>,
2026-12-12T22:35:24.1369794Z    [1m[94m|[0m         [1m[91m^^^^^[0m
2026-12-12T22:35:24.1370162Z    [1m[94m|[0m
2026-12-12T22:35:24.1371094Z    [1m[94m= [0m[1mnote[0m: `Blueprint` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:24.1371712Z 
2026-12-12T22:35:24.1371986Z [1m[91merror[0m[1m: field `to` is never read[0m
2026-12-12T22:35:24.1372703Z   [1m[94m--> [0msrc/definition/loader.rs:60:9
2026-12-12T22:35:24.1373119Z    [1m[94m|[0m
2026-12-12T22:35:24.1373474Z [1m[94m59[0m [1m[94m|[0m pub struct Start {
2026-12-12T22:35:24.1374023Z    [1m[94m|[0m            [1m[94m-----[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:24.1374570Z [1m[94m60[0m [1m[94m|[0m     pub to: String,
2026-12-12T22:35:24.1374995Z    [1m[94m|[0m         [1m[91m^^[0m
2026-12-12T22:35:24.1375351Z    [1m[94m|[0m
2026-12-12T22:35:24.1376094Z    [1m[94m= [0m[1mnote[0m: `Start` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:24.1376703Z 
2026-12-12T22:35:24.1376960Z [1m[91merror[0m[1m: field `description` is never read[0m
2026-12-12T22:35:24.1377474Z   [1m[94m--> [0msrc/definition/loader.rs:94:9
2026-12-12T22:35:24.1377863Z    [1m[94m|[0m
2026-12-12T22:35:24.1378240Z [1m[94m92[0m [1m[94m|[0m pub struct WorkerFrontmatter {
2026-12-12T22:35:24.1378840Z    [1m[94m|[0m            [1m[94m-----------------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:24.1379399Z [1m[94m93[0m [1m[94m|[0m     #[serde(default)]
2026-12-12T22:35:24.1379920Z [1m[94m94[0m [1m[94m|[0m     pub description: Option<String>,
2026-12-12T22:35:24.1380420Z    [1m[94m|[0m         [1m[91m^^^^^^^^^^^[0m
2026-12-12T22:35:24.1381005Z    [1m[94m|[0m
2026-12-12T22:35:24.1381777Z    [1m[94m= [0m[1mnote[0m: `WorkerFrontmatter` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:24.1382400Z 
2026-12-12T22:35:24.1382654Z [1m[91merror[0m[1m: field `plan_json` is never read[0m
2026-12-12T22:35:24.1383126Z   [1m[94m--> [0msrc/execution/workspace.rs:25:9
2026-12-12T22:35:24.1383519Z    [1m[94m|[0m
2026-12-12T22:35:24.1383894Z [1m[94m22[0m [1m[94m|[0m pub struct Workspace {
2026-12-12T22:35:24.1384435Z    [1m[94m|[0m            [1m[94m---------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:24.1384904Z [1m[94m...[0m
2026-12-12T22:35:24.1385288Z [1m[94m25[0m [1m[94m|[0m     pub plan_json: PathBuf,
2026-12-12T22:35:24.1385767Z    [1m[94m|[0m         [1m[91m^^^^^^^^^[0m
2026-12-12T22:35:24.1386019Z 
2026-12-12T22:35:24.1493703Z [1m[91merror[0m[1m: this manual char comparison can be written more succinctly[0m
2026-12-12T22:35:24.1494359Z    [1m[94m--> [0msrc/definition/loader.rs:144:29
2026-12-12T22:35:24.1494726Z     [1m[94m|[0m
2026-12-12T22:35:24.1495158Z [1m[94m144[0m [1m[94m|[0m         .trim_start_matches(|c| c == '\r' || c == '\n')
2026-12-12T22:35:24.1495983Z     [1m[94m|[0m                             [1m[91m^^^^^^^^^^^^^^^^^^^^^^^^^^[0m [1m[91mhelp: consider using an array of `char`: `['\r', '\n']`[0m
2026-12-12T22:35:24.1496528Z     [1m[94m|[0m
2026-12-12T22:35:24.1497527Z     [1m[94m= [0m[1mhelp[0m: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#manual_pattern_char_comparison
2026-12-12T22:35:24.1503210Z     [1m[94m= [0m[1mnote[0m: `-D clippy::manual-pattern-char-comparison` implied by `-D warnings`
2026-12-12T22:35:24.1504163Z     [1m[94m= [0m[1mhelp[0m: to override `-D warnings` add `#[allow(clippy::manual_pattern_char_comparison)]`
2026-12-12T22:35:24.1504599Z 
2026-12-12T22:35:24.1684248Z [1m[91merror[0m: could not compile `stexo` (bin "stexo") due to 6 previous errors
2026-12-12T22:35:24.1739573Z [1m[33mwarning[0m: build failed, waiting for other jobs to finish...
2026-12-12T22:35:24.1740244Z [1m[91merror[0m: could not compile `stexo` (bin "stexo" test) due to 6 previous errors
2026-12-12T22:35:24.1961853Z ##[error]Process completed with exit code 101.
2026-12-12T22:35:24.2106944Z Post job cleanup.
2026-12-12T22:35:24.2817643Z [command]/usr/bin/git version
2026-12-12T22:35:24.2887878Z git version 2.56.1
2026-12-12T22:35:24.2918472Z Temporarily overriding HOME='/home/runner/work/_temp/8397794b-0417-4288-b9f4-c4cf16563673' before making global git config changes
2026-12-12T22:35:24.2919468Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:24.2923321Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:24.2954707Z Removing SSH command configuration
2026-12-12T22:35:24.2960810Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:24.2995643Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:24.3286547Z Removing HTTP extra header
2026-12-12T22:35:24.3287699Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:24.3324291Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:24.3593708Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:24.3599606Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:24.3623486Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:24.3624037Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:24.3624569Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:24.3625028Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:24.3630646Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:24.3650838Z /home/runner/work/_temp/git-credentials-71026f6e-9612-4de9-8ad8-a05295c309cb.config
2026-12-12T22:35:24.3658839Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-71026f6e\-9612\-4de9\-8ad8\-a05295c309cb\.config
2026-12-12T22:35:24.3696911Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:24.3719069Z /home/runner/work/_temp/git-credentials-71026f6e-9612-4de9-8ad8-a05295c309cb.config
2026-12-12T22:35:24.3726075Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-71026f6e\-9612\-4de9\-8ad8\-a05295c309cb\.config
2026-12-12T22:35:24.3756375Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:24.3776826Z /github/runner_temp/git-credentials-71026f6e-9612-4de9-8ad8-a05295c309cb.config
2026-12-12T22:35:24.3784172Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-71026f6e\-9612\-4de9\-8ad8\-a05295c309cb\.config
2026-12-12T22:35:24.3813996Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:24.3834630Z /github/runner_temp/git-credentials-71026f6e-9612-4de9-8ad8-a05295c309cb.config
2026-12-12T22:35:24.3841858Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-71026f6e\-9612\-4de9\-8ad8\-a05295c309cb\.config
2026-12-12T22:35:24.3873767Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:24.4104118Z Removing credentials config '/home/runner/work/_temp/git-credentials-71026f6e-9612-4de9-8ad8-a05295c309cb.config'
2026-12-12T22:35:24.4242863Z Cleaning up orphan processes
```

## job lines — success
```
﻿2026-12-12T22:35:14.3001280Z Current runner version: '2.338.2'
2026-12-12T22:35:14.3028274Z ##[group]Runner Image Provisioner
2026-12-12T22:35:14.3029150Z Hosted Compute Agent
2026-12-12T22:35:14.3029734Z Version: 20261111.635
2026-12-12T22:35:14.3030702Z Commit: b8a594ea514ff44cadb5342986c68b1eac6e22ed
2026-12-12T22:35:14.3031470Z Build Date: 2026-11-11T01:49:01Z
2026-12-12T22:35:14.3032233Z Worker ID: {9492032b-7d16-48e6-9228-188012c72cdf}
2026-12-12T22:35:14.3033003Z Region: us-east-1
2026-12-12T22:35:14.3033533Z Cloud: AWS
2026-12-12T22:35:14.3034089Z ##[endgroup]
2026-12-12T22:35:14.3035639Z ##[group]Operating System
2026-12-12T22:35:14.3036353Z Ubuntu
2026-12-12T22:35:14.3036872Z 26.04.1
2026-12-12T22:35:14.3037407Z LTS
2026-12-12T22:35:14.3037920Z ##[endgroup]
2026-12-12T22:35:14.3038470Z ##[group]Runner Image
2026-12-12T22:35:14.3039126Z Image: ubuntu-26.04
2026-12-12T22:35:14.3039705Z Version: 20261129.15.1
2026-12-12T22:35:14.3041342Z Included Software: https://github.com/actions/runner-images/blob/ubuntu26/20261129.15/images/ubuntu/Ubuntu2604-Readme.md
2026-12-12T22:35:14.3043009Z Image Release: https://github.com/actions/runner-images/releases/tag/ubuntu26%2F20261129.15
2026-12-12T22:35:14.3044033Z ##[endgroup]
2026-12-12T22:35:14.3045383Z ##[group]GITHUB_TOKEN Permissions
2026-12-12T22:35:14.3047723Z Actions: read
2026-12-12T22:35:14.3048323Z Contents: write
2026-12-12T22:35:14.3048880Z Metadata: read
2026-12-12T22:35:14.3049456Z PullRequests: write
2026-12-12T22:35:14.3049967Z ##[endgroup]
2026-12-12T22:35:14.3052801Z Secret source: Actions
2026-12-12T22:35:14.3053727Z Cache mode: write
2026-12-12T22:35:14.3054508Z Prepare workflow directory
2026-12-12T22:35:14.3454523Z Prepare all required actions
2026-12-12T22:35:14.3493947Z Getting action download info
2026-12-12T22:35:14.5409334Z Download action repository 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1' (SHA:3d3c42e5aac5ba805825da76410c181273ba90b1)
2026-12-12T22:35:16.2395544Z Complete job name: lines
2026-12-12T22:35:16.3059083Z ##[group]Run actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
2026-12-12T22:35:16.3060021Z with:
2026-12-12T22:35:16.3060756Z   repository: chussenot/stexo
2026-12-12T22:35:16.3064093Z   token: ***
2026-12-12T22:35:16.3064572Z   ssh-strict: true
2026-12-12T22:35:16.3065011Z   ssh-user: git
2026-12-12T22:35:16.3065442Z   persist-credentials: true
2026-12-12T22:35:16.3065948Z   clean: true
2026-12-12T22:35:16.3066388Z   sparse-checkout-cone-mode: true
2026-12-12T22:35:16.3066905Z   fetch-depth: 1
2026-12-12T22:35:16.3067364Z   fetch-tags: false
2026-12-12T22:35:16.3067802Z   show-progress: true
2026-12-12T22:35:16.3068274Z   lfs: false
2026-12-12T22:35:16.3068694Z   submodules: false
2026-12-12T22:35:16.3069171Z   set-safe-directory: true
2026-12-12T22:35:16.3069670Z   allow-unsafe-pr-checkout: false
2026-12-12T22:35:16.3070513Z env:
2026-12-12T22:35:16.3070966Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:16.3071435Z ##[endgroup]
2026-12-12T22:35:19.3505837Z Syncing repository: chussenot/stexo
2026-12-12T22:35:19.3507707Z ##[group]Getting Git version info
2026-12-12T22:35:19.3508272Z Working directory is '/home/runner/work/stexo/stexo'
2026-12-12T22:35:19.3508916Z [command]/usr/bin/git version
2026-12-12T22:35:19.3509403Z git version 2.56.1
2026-12-12T22:35:19.3511256Z ##[endgroup]
2026-12-12T22:35:19.3515887Z Temporarily overriding HOME='/home/runner/work/_temp/f8c5e5f3-1167-426b-b8a9-1909805e82d5' before making global git config changes
2026-12-12T22:35:19.3516928Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:19.3517746Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:19.4033724Z Deleting the contents of '/home/runner/work/stexo/stexo'
2026-12-12T22:35:19.4034873Z ##[group]Determining repository object format
2026-12-12T22:35:19.4035520Z ##[endgroup]
2026-12-12T22:35:19.4036030Z ##[group]Initializing the repository
2026-12-12T22:35:19.4042305Z [command]/usr/bin/git init /home/runner/work/stexo/stexo
2026-12-12T22:35:19.4878543Z hint: Using 'master' as the name for the initial branch. This default branch name
2026-12-12T22:35:19.4879473Z hint: will change to "main" in Git 3.0. To configure the initial branch name
2026-12-12T22:35:19.4879996Z hint: to use in all of your new repositories, which will suppress this warning,
2026-12-12T22:35:19.4880817Z hint: call:
2026-12-12T22:35:19.4881156Z hint:
2026-12-12T22:35:19.4881525Z hint: 	git config --global init.defaultBranch <name>
2026-12-12T22:35:19.4881865Z hint:
2026-12-12T22:35:19.4882258Z hint: Names commonly chosen instead of 'master' are 'main', 'trunk' and
2026-12-12T22:35:19.4882843Z hint: 'development'. The just-created branch can be renamed via this command:
2026-12-12T22:35:19.4883312Z hint:
2026-12-12T22:35:19.4883651Z hint: 	git branch -m <name>
2026-12-12T22:35:19.4883952Z hint:
2026-12-12T22:35:19.4884382Z hint: Disable this message with "git config set advice.defaultBranchName false"
2026-12-12T22:35:19.4897272Z Initialized empty Git repository in /home/runner/work/stexo/stexo/.git/
2026-12-12T22:35:19.4907122Z [command]/usr/bin/git remote add origin https://github.com/chussenot/stexo
2026-12-12T22:35:19.4967175Z ##[endgroup]
2026-12-12T22:35:19.4967833Z ##[group]Disabling automatic garbage collection
2026-12-12T22:35:19.4970553Z [command]/usr/bin/git config --local gc.auto 0
2026-12-12T22:35:19.4993911Z ##[endgroup]
2026-12-12T22:35:19.4995129Z ##[group]Setting up auth
2026-12-12T22:35:19.4995760Z Removing SSH command configuration
2026-12-12T22:35:19.4998835Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:19.5021759Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:19.8374420Z Removing HTTP extra header
2026-12-12T22:35:19.8380114Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:19.8398983Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:19.8571831Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:19.8576866Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:19.8605915Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:19.8785792Z [command]/usr/bin/git config --file /home/runner/work/_temp/git-credentials-a849b0f0-28fb-41bd-9524-68c1ebf03e33.config http.https://github.com/.extraheader AUTHORIZATION: basic ***
2026-12-12T22:35:19.8812516Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git.path /home/runner/work/_temp/git-credentials-a849b0f0-28fb-41bd-9524-68c1ebf03e33.config
2026-12-12T22:35:19.8832400Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path /home/runner/work/_temp/git-credentials-a849b0f0-28fb-41bd-9524-68c1ebf03e33.config
2026-12-12T22:35:19.8857908Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git.path /github/runner_temp/git-credentials-a849b0f0-28fb-41bd-9524-68c1ebf03e33.config
2026-12-12T22:35:19.8881571Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git/worktrees/*.path /github/runner_temp/git-credentials-a849b0f0-28fb-41bd-9524-68c1ebf03e33.config
2026-12-12T22:35:19.8895708Z ##[endgroup]
2026-12-12T22:35:19.8896242Z ##[group]Fetching the repository
2026-12-12T22:35:19.8900667Z [command]/usr/bin/git -c protocol.version=2 fetch --no-tags --prune --no-recurse-submodules --depth=1 origin +3c90138d466d43fb80bef36f70b36068a719b549:refs/remotes/pull/1/merge
2026-12-12T22:35:20.2002614Z From https://github.com/chussenot/stexo
2026-12-12T22:35:20.2003309Z  * [new ref]         3c90138d466d43fb80bef36f70b36068a719b549 -> pull/1/merge
2026-12-12T22:35:20.2007736Z ##[endgroup]
2026-12-12T22:35:20.2008643Z ##[group]Determining the checkout info
2026-12-12T22:35:20.2009382Z ##[endgroup]
2026-12-12T22:35:20.2012849Z [command]/usr/bin/git sparse-checkout disable
2026-12-12T22:35:20.2064271Z [command]/usr/bin/git config --local --unset-all extensions.worktreeConfig
2026-12-12T22:35:20.2089649Z ##[group]Checking out the ref
2026-12-12T22:35:20.2090152Z [command]/usr/bin/git checkout --progress --force refs/remotes/pull/1/merge
2026-12-12T22:35:20.2162878Z Note: switching to 'refs/remotes/pull/1/merge'.
2026-12-12T22:35:20.2163751Z 
2026-12-12T22:35:20.2164542Z You are in 'detached HEAD' state. You can look around, make experimental
2026-12-12T22:35:20.2165072Z changes and commit them, and you can discard any commits you make in this
2026-12-12T22:35:20.2165580Z state without impacting any branches by switching back to a branch.
2026-12-12T22:35:20.2165837Z 
2026-12-12T22:35:20.2166077Z If you want to create a new branch to retain commits you create, you may
2026-12-12T22:35:20.2166500Z do so (now or later) by using -c with the switch command. Example:
2026-12-12T22:35:20.2166791Z 
2026-12-12T22:35:20.2166900Z   git switch -c <new-branch-name>
2026-12-12T22:35:20.2167128Z 
2026-12-12T22:35:20.2167229Z Or undo this operation with:
2026-12-12T22:35:20.2167450Z 
2026-12-12T22:35:20.2167551Z   git switch -
2026-12-12T22:35:20.2167738Z 
2026-12-12T22:35:20.2167948Z Turn off this advice by setting config variable advice.detachedHead to false
2026-12-12T22:35:20.2168240Z 
2026-12-12T22:35:20.2168526Z HEAD is now at 3c90138 Merge 005eaaa78ee98b1b2f61b6ff58d7e5bf09fdff3d into efb028265bf102cbc0c0bd80bf1f40524b574d96
2026-12-12T22:35:20.2176024Z ##[endgroup]
2026-12-12T22:35:20.2226721Z [command]/usr/bin/git log -1 --format=%H
2026-12-12T22:35:20.2244843Z 3c90138d466d43fb80bef36f70b36068a719b549
2026-12-12T22:35:20.2412372Z ##[group]Run bash scripts/check-lines.sh github
2026-12-12T22:35:20.2412827Z [36;1mbash scripts/check-lines.sh github[0m
2026-12-12T22:35:20.2434678Z shell: /usr/bin/bash -e {0}
2026-12-12T22:35:20.2435052Z env:
2026-12-12T22:35:20.2435275Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:20.2435539Z ##[endgroup]
2026-12-12T22:35:20.2766467Z file length: every file is inside the ~200-800 line house rule (code before tests)
2026-12-12T22:35:20.2875189Z Post job cleanup.
2026-12-12T22:35:20.3550180Z [command]/usr/bin/git version
2026-12-12T22:35:20.3581030Z git version 2.56.1
2026-12-12T22:35:20.3605560Z Temporarily overriding HOME='/home/runner/work/_temp/0adfe6fc-a35d-4fa6-bf1b-428c41c96571' before making global git config changes
2026-12-12T22:35:20.3606459Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:20.3609021Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:20.3636480Z Removing SSH command configuration
2026-12-12T22:35:20.3640259Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:20.3665339Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:20.3866435Z Removing HTTP extra header
2026-12-12T22:35:20.3875902Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:20.3906394Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:20.4109976Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:20.4121124Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:20.4138998Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:20.4139886Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:20.4141378Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:20.4142226Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:20.4144412Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:20.4165705Z /home/runner/work/_temp/git-credentials-a849b0f0-28fb-41bd-9524-68c1ebf03e33.config
2026-12-12T22:35:20.4168353Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-a849b0f0\-28fb\-41bd\-9524\-68c1ebf03e33\.config
2026-12-12T22:35:20.4198099Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:20.4213110Z /home/runner/work/_temp/git-credentials-a849b0f0-28fb-41bd-9524-68c1ebf03e33.config
2026-12-12T22:35:20.4219039Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-a849b0f0\-28fb\-41bd\-9524\-68c1ebf03e33\.config
2026-12-12T22:35:20.4239612Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:20.4253297Z /github/runner_temp/git-credentials-a849b0f0-28fb-41bd-9524-68c1ebf03e33.config
2026-12-12T22:35:20.4260581Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-a849b0f0\-28fb\-41bd\-9524\-68c1ebf03e33\.config
2026-12-12T22:35:20.4282647Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:20.4298468Z /github/runner_temp/git-credentials-a849b0f0-28fb-41bd-9524-68c1ebf03e33.config
2026-12-12T22:35:20.4302627Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-a849b0f0\-28fb\-41bd\-9524\-68c1ebf03e33\.config
2026-12-12T22:35:20.4323302Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:20.4499806Z Removing credentials config '/home/runner/work/_temp/git-credentials-a849b0f0-28fb-41bd-9524-68c1ebf03e33.config'
2026-12-12T22:35:20.4612177Z Cleaning up orphan processes
```

## job commits — success
```
﻿2026-12-12T22:35:13.7834422Z Current runner version: '2.338.2'
2026-12-12T22:35:13.7857616Z ##[group]Runner Image Provisioner
2026-12-12T22:35:13.7858467Z Hosted Compute Agent
2026-12-12T22:35:13.7859116Z Version: 20261111.635
2026-12-12T22:35:13.7859764Z Commit: b8a594ea514ff44cadb5342986c68b1eac6e22ed
2026-12-12T22:35:13.7860522Z Build Date: 2026-11-11T01:49:01Z
2026-12-12T22:35:13.7861448Z Worker ID: {ec59e8ca-8959-447c-8f79-dd2b343af269}
2026-12-12T22:35:13.7862150Z Region: eastus
2026-12-12T22:35:13.7862703Z Cloud: Azure
2026-12-12T22:35:13.7863216Z ##[endgroup]
2026-12-12T22:35:13.7864527Z ##[group]Operating System
2026-12-12T22:35:13.7865206Z Ubuntu
2026-12-12T22:35:13.7865704Z 26.04.1
2026-12-12T22:35:13.7866227Z LTS
2026-12-12T22:35:13.7866718Z ##[endgroup]
2026-12-12T22:35:13.7867315Z ##[group]Runner Image
2026-12-12T22:35:13.7867951Z Image: ubuntu-26.04
2026-12-12T22:35:13.7868505Z Version: 20261129.15.1
2026-12-12T22:35:13.7869824Z Included Software: https://github.com/actions/runner-images/blob/ubuntu26/20261129.15/images/ubuntu/Ubuntu2604-Readme.md
2026-12-12T22:35:13.7871634Z Image Release: https://github.com/actions/runner-images/releases/tag/ubuntu26%2F20261129.15
2026-12-12T22:35:13.7872606Z ##[endgroup]
2026-12-12T22:35:13.7873859Z ##[group]GITHUB_TOKEN Permissions
2026-12-12T22:35:13.7876187Z Actions: read
2026-12-12T22:35:13.7876612Z Contents: write
2026-12-12T22:35:13.7877058Z Metadata: read
2026-12-12T22:35:13.7877434Z PullRequests: write
2026-12-12T22:35:13.7877814Z ##[endgroup]
2026-12-12T22:35:13.7879259Z Secret source: Actions
2026-12-12T22:35:13.7879869Z Cache mode: write
2026-12-12T22:35:13.7880599Z Prepare workflow directory
2026-12-12T22:35:13.8143159Z Prepare all required actions
2026-12-12T22:35:13.8177424Z Getting action download info
2026-12-12T22:35:14.0531336Z Download action repository 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1' (SHA:3d3c42e5aac5ba805825da76410c181273ba90b1)
2026-12-12T22:35:14.1138025Z Download action repository 'cocogitto/cocogitto-action@52d0023b4396897f1815648e553db2ab8d782f3a' (SHA:52d0023b4396897f1815648e553db2ab8d782f3a)
2026-12-12T22:35:14.2823509Z Complete job name: commits
2026-12-12T22:35:14.3424494Z ##[group]Run actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
2026-12-12T22:35:14.3425330Z with:
2026-12-12T22:35:14.3425710Z   fetch-depth: 0
2026-12-12T22:35:14.3426210Z   repository: chussenot/stexo
2026-12-12T22:35:14.3429377Z   token: ***
2026-12-12T22:35:14.3429782Z   ssh-strict: true
2026-12-12T22:35:14.3430202Z   ssh-user: git
2026-12-12T22:35:14.3430651Z   persist-credentials: true
2026-12-12T22:35:14.3431524Z   clean: true
2026-12-12T22:35:14.3431980Z   sparse-checkout-cone-mode: true
2026-12-12T22:35:14.3432465Z   fetch-tags: false
2026-12-12T22:35:14.3432895Z   show-progress: true
2026-12-12T22:35:14.3433303Z   lfs: false
2026-12-12T22:35:14.3433712Z   submodules: false
2026-12-12T22:35:14.3434122Z   set-safe-directory: true
2026-12-12T22:35:14.3434566Z   allow-unsafe-pr-checkout: false
2026-12-12T22:35:14.3435222Z env:
2026-12-12T22:35:14.3435640Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:14.3436077Z ##[endgroup]
2026-12-12T22:35:14.5936890Z Syncing repository: chussenot/stexo
2026-12-12T22:35:14.5939095Z ##[group]Getting Git version info
2026-12-12T22:35:14.5940314Z Working directory is '/home/runner/work/stexo/stexo'
2026-12-12T22:35:14.5942225Z [command]/usr/bin/git version
2026-12-12T22:35:14.5943007Z git version 2.56.1
2026-12-12T22:35:14.5946410Z ##[endgroup]
2026-12-12T22:35:14.5953933Z Temporarily overriding HOME='/home/runner/work/_temp/eabf2f46-9cf4-4490-b954-528aaf38e819' before making global git config changes
2026-12-12T22:35:14.5956523Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:14.5958539Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:14.6009349Z Deleting the contents of '/home/runner/work/stexo/stexo'
2026-12-12T22:35:14.6012276Z ##[group]Determining repository object format
2026-12-12T22:35:14.6014730Z ##[endgroup]
2026-12-12T22:35:14.6017093Z ##[group]Initializing the repository
2026-12-12T22:35:14.6018769Z [command]/usr/bin/git init /home/runner/work/stexo/stexo
2026-12-12T22:35:14.6109464Z hint: Using 'master' as the name for the initial branch. This default branch name
2026-12-12T22:35:14.6112897Z hint: will change to "main" in Git 3.0. To configure the initial branch name
2026-12-12T22:35:14.6115699Z hint: to use in all of your new repositories, which will suppress this warning,
2026-12-12T22:35:14.6118151Z hint: call:
2026-12-12T22:35:14.6119724Z hint:
2026-12-12T22:35:14.6121815Z hint: 	git config --global init.defaultBranch <name>
2026-12-12T22:35:14.6124144Z hint:
2026-12-12T22:35:14.6126080Z hint: Names commonly chosen instead of 'master' are 'main', 'trunk' and
2026-12-12T22:35:14.6129530Z hint: 'development'. The just-created branch can be renamed via this command:
2026-12-12T22:35:14.6135150Z hint:
2026-12-12T22:35:14.6136280Z hint: 	git branch -m <name>
2026-12-12T22:35:14.6137610Z hint:
2026-12-12T22:35:14.6139245Z hint: Disable this message with "git config set advice.defaultBranchName false"
2026-12-12T22:35:14.6141920Z Initialized empty Git repository in /home/runner/work/stexo/stexo/.git/
2026-12-12T22:35:14.6145907Z [command]/usr/bin/git remote add origin https://github.com/chussenot/stexo
2026-12-12T22:35:14.6177642Z ##[endgroup]
2026-12-12T22:35:14.6179650Z ##[group]Disabling automatic garbage collection
2026-12-12T22:35:14.6191894Z [command]/usr/bin/git config --local gc.auto 0
2026-12-12T22:35:14.6224907Z ##[endgroup]
2026-12-12T22:35:14.6226890Z ##[group]Setting up auth
2026-12-12T22:35:14.6228564Z Removing SSH command configuration
2026-12-12T22:35:14.6230558Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:14.6258180Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:14.6628554Z Removing HTTP extra header
2026-12-12T22:35:14.6634065Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:14.6656674Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:14.6826737Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:14.6828890Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:14.6849611Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:14.7010811Z [command]/usr/bin/git config --file /home/runner/work/_temp/git-credentials-b61bebbb-12ab-4705-9ae8-aeff5ad447e7.config http.https://github.com/.extraheader AUTHORIZATION: basic ***
2026-12-12T22:35:14.7033790Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git.path /home/runner/work/_temp/git-credentials-b61bebbb-12ab-4705-9ae8-aeff5ad447e7.config
2026-12-12T22:35:14.7056933Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path /home/runner/work/_temp/git-credentials-b61bebbb-12ab-4705-9ae8-aeff5ad447e7.config
2026-12-12T22:35:14.7080631Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git.path /github/runner_temp/git-credentials-b61bebbb-12ab-4705-9ae8-aeff5ad447e7.config
2026-12-12T22:35:14.7103563Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git/worktrees/*.path /github/runner_temp/git-credentials-b61bebbb-12ab-4705-9ae8-aeff5ad447e7.config
2026-12-12T22:35:14.7123565Z ##[endgroup]
2026-12-12T22:35:14.7125006Z ##[group]Fetching the repository
2026-12-12T22:35:14.7128288Z [command]/usr/bin/git -c protocol.version=2 fetch --no-tags --prune --no-recurse-submodules origin +refs/heads/*:refs/remotes/origin/* +refs/tags/*:refs/tags/* +3c90138d466d43fb80bef36f70b36068a719b549:refs/remotes/pull/1/merge
2026-12-12T22:35:14.9697839Z From https://github.com/chussenot/stexo
2026-12-12T22:35:14.9699384Z  * [new branch]      ci/phase2-checks                         -> origin/ci/phase2-checks
2026-12-12T22:35:14.9701582Z  * [new branch]      main                                     -> origin/main
2026-12-12T22:35:14.9703175Z  * [new ref]         3c90138d466d43fb80bef36f70b36068a719b549 -> pull/1/merge
2026-12-12T22:35:14.9706288Z ##[endgroup]
2026-12-12T22:35:14.9707511Z ##[group]Determining the checkout info
2026-12-12T22:35:14.9708894Z ##[endgroup]
2026-12-12T22:35:14.9709702Z [command]/usr/bin/git sparse-checkout disable
2026-12-12T22:35:14.9757822Z [command]/usr/bin/git config --local --unset-all extensions.worktreeConfig
2026-12-12T22:35:14.9780731Z ##[group]Checking out the ref
2026-12-12T22:35:14.9782707Z [command]/usr/bin/git checkout --progress --force refs/remotes/pull/1/merge
2026-12-12T22:35:14.9831863Z Note: switching to 'refs/remotes/pull/1/merge'.
2026-12-12T22:35:14.9832836Z 
2026-12-12T22:35:14.9833574Z You are in 'detached HEAD' state. You can look around, make experimental
2026-12-12T22:35:14.9835226Z changes and commit them, and you can discard any commits you make in this
2026-12-12T22:35:14.9836998Z state without impacting any branches by switching back to a branch.
2026-12-12T22:35:14.9838260Z 
2026-12-12T22:35:14.9838981Z If you want to create a new branch to retain commits you create, you may
2026-12-12T22:35:14.9840569Z do so (now or later) by using -c with the switch command. Example:
2026-12-12T22:35:14.9841790Z 
2026-12-12T22:35:14.9842216Z   git switch -c <new-branch-name>
2026-12-12T22:35:14.9842952Z 
2026-12-12T22:35:14.9843318Z Or undo this operation with:
2026-12-12T22:35:14.9843840Z 
2026-12-12T22:35:14.9844167Z   git switch -
2026-12-12T22:35:14.9844553Z 
2026-12-12T22:35:14.9845492Z Turn off this advice by setting config variable advice.detachedHead to false
2026-12-12T22:35:14.9846482Z 
2026-12-12T22:35:14.9847668Z HEAD is now at 3c90138 Merge 005eaaa78ee98b1b2f61b6ff58d7e5bf09fdff3d into efb028265bf102cbc0c0bd80bf1f40524b574d96
2026-12-12T22:35:14.9851294Z ##[endgroup]
2026-12-12T22:35:14.9873040Z [command]/usr/bin/git log -1 --format=%H
2026-12-12T22:35:14.9889721Z 3c90138d466d43fb80bef36f70b36068a719b549
2026-12-12T22:35:15.0183142Z ##[group]Run cocogitto/cocogitto-action@52d0023b4396897f1815648e553db2ab8d782f3a
2026-12-12T22:35:15.0184438Z with:
2026-12-12T22:35:15.0185122Z   install-only: true
2026-12-12T22:35:15.0185902Z   git-user: github-actions
2026-12-12T22:35:15.0186883Z   git-user-email: github-actions[bot]@users.noreply.github.com
2026-12-12T22:35:15.0187934Z env:
2026-12-12T22:35:15.0188606Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:15.0189381Z ##[endgroup]
2026-12-12T22:35:15.0246933Z ##[start-action display=Run echo Installing cocogitto;id=__cocogitto_cocogitto-action.__run]
2026-12-12T22:35:15.0301811Z ##[group]Run echo Installing cocogitto
2026-12-12T22:35:15.0302827Z [36;1mecho Installing cocogitto[0m
2026-12-12T22:35:15.0326827Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-12T22:35:15.0327943Z env:
2026-12-12T22:35:15.0328622Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:15.0329411Z ##[endgroup]
2026-12-12T22:35:15.0389279Z Installing cocogitto
2026-12-12T22:35:15.0406697Z ##[end-action id=__cocogitto_cocogitto-action.__run;outcome=success;conclusion=success;duration_ms=15]
2026-12-12T22:35:15.0412617Z ##[start-action display=Run ${GITHUB_ACTION_PATH}/install.sh;id=__cocogitto_cocogitto-action.install]
2026-12-12T22:35:15.0453713Z ##[group]Run ${GITHUB_ACTION_PATH}/install.sh
2026-12-12T22:35:15.0454781Z [36;1m${GITHUB_ACTION_PATH}/install.sh[0m
2026-12-12T22:35:15.0471164Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-12T22:35:15.0472197Z env:
2026-12-12T22:35:15.0472916Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:15.0473685Z ##[endgroup]
2026-12-12T22:35:15.0571747Z Downloading cocogitto version 7.0.0 for x86_64-unknown-linux-musl from https://github.com/cocogitto/cocogitto/releases/download/7.0.0/cocogitto-7.0.0-x86_64-unknown-linux-musl.tar.gz
2026-12-12T22:35:15.0654495Z   % Total    % Received % Xferd  Average Speed  Time    Time    Time   Current
2026-12-12T22:35:15.0656566Z                                  Dload  Upload  Total   Spent   Left   Speed
2026-12-12T22:35:15.0657544Z 
2026-12-12T22:35:15.1806075Z   0      0   0      0   0      0      0      0                              0
2026-12-12T22:35:15.1807714Z   0      0   0      0   0      0      0      0                              0
2026-12-12T22:35:15.1809046Z   0      0   0      0   0      0      0      0                              0
2026-12-12T22:35:15.1809749Z 
2026-12-12T22:35:15.2296801Z   0      0   0      0   0      0      0      0                              0
2026-12-12T22:35:15.2299237Z 100  3.05M 100  3.05M   0      0 18.55M      0                              0
2026-12-12T22:35:15.2301454Z 100  3.05M 100  3.05M   0      0 18.54M      0                              0
2026-12-12T22:35:15.2303554Z 100  3.05M 100  3.05M   0      0 18.54M      0                              0
2026-12-12T22:35:15.2670682Z ##[end-action id=__cocogitto_cocogitto-action.install;outcome=success;conclusion=success;duration_ms=225]
2026-12-12T22:35:15.2679207Z ##[start-action display=Run echo Running cocogitto;id=__cocogitto_cocogitto-action.__run_2]
2026-12-12T22:35:15.2718466Z ##[group]Run echo Running cocogitto
2026-12-12T22:35:15.2719354Z [36;1mecho Running cocogitto[0m
2026-12-12T22:35:15.2737558Z shell: /usr/bin/bash --noprofile --norc -e -o pipefail {0}
2026-12-12T22:35:15.2738561Z env:
2026-12-12T22:35:15.2739202Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:15.2739927Z ##[endgroup]
2026-12-12T22:35:15.2777752Z Running cocogitto
2026-12-12T22:35:15.2787693Z ##[end-action id=__cocogitto_cocogitto-action.__run_2;outcome=success;conclusion=success;duration_ms=10]
2026-12-12T22:35:15.2793098Z ##[start-action display=Run echo "$HOME/.local/bin" >> $GITHUB_PATH;id=__cocogitto_cocogitto-action.add-to-path]
2026-12-12T22:35:15.2831974Z ##[group]Run echo "$HOME/.local/bin" >> $GITHUB_PATH
2026-12-12T22:35:15.2832995Z [36;1mecho "$HOME/.local/bin" >> $GITHUB_PATH[0m
2026-12-12T22:35:15.2857505Z shell: /usr/bin/sh -e {0}
2026-12-12T22:35:15.2858273Z env:
2026-12-12T22:35:15.2859096Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:15.2859803Z ##[endgroup]
2026-12-12T22:35:15.2910774Z ##[end-action id=__cocogitto_cocogitto-action.add-to-path;outcome=success;conclusion=success;duration_ms=11]
2026-12-12T22:35:15.2934639Z ##[start-action display=Run ${GITHUB_ACTION_PATH}/cog.sh \;id=__cocogitto_cocogitto-action.cog]
2026-12-12T22:35:15.2953180Z ##[end-action id=__cocogitto_cocogitto-action.cog;outcome=skipped;conclusion=skipped;duration_ms=0]
2026-12-12T22:35:15.3032049Z ##[group]Run cog check --ignore-merge-commits "${BASE}..HEAD"
2026-12-12T22:35:15.3033169Z [36;1mcog check --ignore-merge-commits "${BASE}..HEAD"[0m
2026-12-12T22:35:15.3051894Z shell: /usr/bin/bash -e {0}
2026-12-12T22:35:15.3052747Z env:
2026-12-12T22:35:15.3053369Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:15.3054161Z   BASE: efb028265bf102cbc0c0bd80bf1f40524b574d96
2026-12-12T22:35:15.3055035Z ##[endgroup]
2026-12-12T22:35:15.3121503Z No errored commits
2026-12-12T22:35:15.3121998Z 
2026-12-12T22:35:15.3297801Z Post job cleanup.
2026-12-12T22:35:15.3951568Z [command]/usr/bin/git version
2026-12-12T22:35:15.3982878Z git version 2.56.1
2026-12-12T22:35:15.4012236Z Temporarily overriding HOME='/home/runner/work/_temp/08acc74e-cb26-481c-9651-afad15002ec9' before making global git config changes
2026-12-12T22:35:15.4014216Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:15.4016091Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:15.4040579Z Removing SSH command configuration
2026-12-12T22:35:15.4045433Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:15.4070693Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:15.4291443Z Removing HTTP extra header
2026-12-12T22:35:15.4296431Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:15.4325138Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:15.4501373Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:15.4511536Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:15.4531835Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:15.4533709Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:15.4535417Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:15.4536959Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:15.4540461Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:15.4557456Z /home/runner/work/_temp/git-credentials-b61bebbb-12ab-4705-9ae8-aeff5ad447e7.config
2026-12-12T22:35:15.4565056Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-b61bebbb\-12ab\-4705\-9ae8\-aeff5ad447e7\.config
2026-12-12T22:35:15.4597830Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:15.4620144Z /home/runner/work/_temp/git-credentials-b61bebbb-12ab-4705-9ae8-aeff5ad447e7.config
2026-12-12T22:35:15.4627885Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-b61bebbb\-12ab\-4705\-9ae8\-aeff5ad447e7\.config
2026-12-12T22:35:15.4652546Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:15.4666233Z /github/runner_temp/git-credentials-b61bebbb-12ab-4705-9ae8-aeff5ad447e7.config
2026-12-12T22:35:15.4702961Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-b61bebbb\-12ab\-4705\-9ae8\-aeff5ad447e7\.config
2026-12-12T22:35:15.4728905Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:15.4742523Z /github/runner_temp/git-credentials-b61bebbb-12ab-4705-9ae8-aeff5ad447e7.config
2026-12-12T22:35:15.4748397Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-b61bebbb\-12ab\-4705\-9ae8\-aeff5ad447e7\.config
2026-12-12T22:35:15.4773785Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:15.4932617Z Removing credentials config '/home/runner/work/_temp/git-credentials-b61bebbb-12ab-4705-9ae8-aeff5ad447e7.config'
2026-12-12T22:35:15.5058490Z Cleaning up orphan processes
```

## job test — success
```
﻿2026-12-12T22:35:14.8158306Z Current runner version: '2.338.2'
2026-12-12T22:35:14.8183329Z ##[group]Runner Image Provisioner
2026-12-12T22:35:14.8184166Z Hosted Compute Agent
2026-12-12T22:35:14.8184720Z Version: 20261111.635
2026-12-12T22:35:14.8185232Z Commit: b8a594ea514ff44cadb5342986c68b1eac6e22ed
2026-12-12T22:35:14.8185900Z Build Date: 2026-11-11T01:49:01Z
2026-12-12T22:35:14.8186473Z Worker ID: {824d13ae-3b78-40d6-a77f-b4e87e4ce3c6}
2026-12-12T22:35:14.8187132Z Region: westus2
2026-12-12T22:35:14.8187627Z Cloud: Azure
2026-12-12T22:35:14.8188064Z ##[endgroup]
2026-12-12T22:35:14.8189299Z ##[group]Operating System
2026-12-12T22:35:14.8189824Z Ubuntu
2026-12-12T22:35:14.8190309Z 26.04.1
2026-12-12T22:35:14.8190799Z LTS
2026-12-12T22:35:14.8191481Z ##[endgroup]
2026-12-12T22:35:14.8191992Z ##[group]Runner Image
2026-12-12T22:35:14.8192544Z Image: ubuntu-26.04
2026-12-12T22:35:14.8193045Z Version: 20261129.15.1
2026-12-12T22:35:14.8194127Z Included Software: https://github.com/actions/runner-images/blob/ubuntu26/20261129.15/images/ubuntu/Ubuntu2604-Readme.md
2026-12-12T22:35:14.8195416Z Image Release: https://github.com/actions/runner-images/releases/tag/ubuntu26%2F20261129.15
2026-12-12T22:35:14.8196260Z ##[endgroup]
2026-12-12T22:35:14.8197432Z ##[group]GITHUB_TOKEN Permissions
2026-12-12T22:35:14.8199191Z Actions: read
2026-12-12T22:35:14.8199743Z Contents: write
2026-12-12T22:35:14.8200234Z Metadata: read
2026-12-12T22:35:14.8200754Z PullRequests: write
2026-12-12T22:35:14.8201648Z ##[endgroup]
2026-12-12T22:35:14.8203578Z Secret source: Actions
2026-12-12T22:35:14.8204448Z Cache mode: write
2026-12-12T22:35:14.8205059Z Prepare workflow directory
2026-12-12T22:35:14.8555208Z Prepare all required actions
2026-12-12T22:35:14.8598447Z Getting action download info
2026-12-12T22:35:15.2376769Z Download action repository 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1' (SHA:3d3c42e5aac5ba805825da76410c181273ba90b1)
2026-12-12T22:35:15.3320007Z Download action repository 'Swatinem/rust-cache@eedcf2fb1c22f010a0eb66b92f378c110977f266' (SHA:eedcf2fb1c22f010a0eb66b92f378c110977f266)
2026-12-12T22:35:15.6857307Z Complete job name: test
2026-12-12T22:35:15.7641843Z ##[group]Run actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
2026-12-12T22:35:15.7642852Z with:
2026-12-12T22:35:15.7643271Z   repository: chussenot/stexo
2026-12-12T22:35:15.7646636Z   token: ***
2026-12-12T22:35:15.7647033Z   ssh-strict: true
2026-12-12T22:35:15.7647438Z   ssh-user: git
2026-12-12T22:35:15.7647842Z   persist-credentials: true
2026-12-12T22:35:15.7648267Z   clean: true
2026-12-12T22:35:15.7648667Z   sparse-checkout-cone-mode: true
2026-12-12T22:35:15.7649122Z   fetch-depth: 1
2026-12-12T22:35:15.7649515Z   fetch-tags: false
2026-12-12T22:35:15.7649924Z   show-progress: true
2026-12-12T22:35:15.7650328Z   lfs: false
2026-12-12T22:35:15.7650696Z   submodules: false
2026-12-12T22:35:15.7651254Z   set-safe-directory: true
2026-12-12T22:35:15.7651739Z   allow-unsafe-pr-checkout: false
2026-12-12T22:35:15.7652374Z env:
2026-12-12T22:35:15.7652754Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:15.7653213Z ##[endgroup]
2026-12-12T22:35:16.0446242Z Syncing repository: chussenot/stexo
2026-12-12T22:35:16.0448210Z ##[group]Getting Git version info
2026-12-12T22:35:16.0448890Z Working directory is '/home/runner/work/stexo/stexo'
2026-12-12T22:35:16.0449823Z [command]/usr/bin/git version
2026-12-12T22:35:16.0478402Z git version 2.56.1
2026-12-12T22:35:16.0497270Z ##[endgroup]
2026-12-12T22:35:16.0506797Z Temporarily overriding HOME='/home/runner/work/_temp/c15078df-5915-44c7-a086-1faaa168a2b9' before making global git config changes
2026-12-12T22:35:16.0511323Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:16.0512435Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:16.0574837Z Deleting the contents of '/home/runner/work/stexo/stexo'
2026-12-12T22:35:16.0584643Z ##[group]Determining repository object format
2026-12-12T22:35:16.0585913Z ##[endgroup]
2026-12-12T22:35:16.0587103Z ##[group]Initializing the repository
2026-12-12T22:35:16.0590652Z [command]/usr/bin/git init /home/runner/work/stexo/stexo
2026-12-12T22:35:16.0710646Z hint: Using 'master' as the name for the initial branch. This default branch name
2026-12-12T22:35:16.0712392Z hint: will change to "main" in Git 3.0. To configure the initial branch name
2026-12-12T22:35:16.0713743Z hint: to use in all of your new repositories, which will suppress this warning,
2026-12-12T22:35:16.0714838Z hint: call:
2026-12-12T22:35:16.0715456Z hint:
2026-12-12T22:35:16.0716221Z hint: 	git config --global init.defaultBranch <name>
2026-12-12T22:35:16.0717134Z hint:
2026-12-12T22:35:16.0717987Z hint: Names commonly chosen instead of 'master' are 'main', 'trunk' and
2026-12-12T22:35:16.0719337Z hint: 'development'. The just-created branch can be renamed via this command:
2026-12-12T22:35:16.0720427Z hint:
2026-12-12T22:35:16.0721178Z hint: 	git branch -m <name>
2026-12-12T22:35:16.0721895Z hint:
2026-12-12T22:35:16.0722805Z hint: Disable this message with "git config set advice.defaultBranchName false"
2026-12-12T22:35:16.0733321Z Initialized empty Git repository in /home/runner/work/stexo/stexo/.git/
2026-12-12T22:35:16.0746474Z [command]/usr/bin/git remote add origin https://github.com/chussenot/stexo
2026-12-12T22:35:16.0810711Z ##[endgroup]
2026-12-12T22:35:16.0813136Z ##[group]Disabling automatic garbage collection
2026-12-12T22:35:16.0820635Z [command]/usr/bin/git config --local gc.auto 0
2026-12-12T22:35:16.0868549Z ##[endgroup]
2026-12-12T22:35:16.0871010Z ##[group]Setting up auth
2026-12-12T22:35:16.0872167Z Removing SSH command configuration
2026-12-12T22:35:16.0875358Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:16.0928095Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:16.1421407Z Removing HTTP extra header
2026-12-12T22:35:16.1427918Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:16.1462740Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:16.1721677Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:16.1725574Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:16.1758190Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:16.2025126Z [command]/usr/bin/git config --file /home/runner/work/_temp/git-credentials-8959a0ca-4854-4398-9e19-0ba18c14d88d.config http.https://github.com/.extraheader AUTHORIZATION: basic ***
2026-12-12T22:35:16.2063367Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git.path /home/runner/work/_temp/git-credentials-8959a0ca-4854-4398-9e19-0ba18c14d88d.config
2026-12-12T22:35:16.2094127Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path /home/runner/work/_temp/git-credentials-8959a0ca-4854-4398-9e19-0ba18c14d88d.config
2026-12-12T22:35:16.2126888Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git.path /github/runner_temp/git-credentials-8959a0ca-4854-4398-9e19-0ba18c14d88d.config
2026-12-12T22:35:16.2157757Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git/worktrees/*.path /github/runner_temp/git-credentials-8959a0ca-4854-4398-9e19-0ba18c14d88d.config
2026-12-12T22:35:16.2186782Z ##[endgroup]
2026-12-12T22:35:16.2187579Z ##[group]Fetching the repository
2026-12-12T22:35:16.2193376Z [command]/usr/bin/git -c protocol.version=2 fetch --no-tags --prune --no-recurse-submodules --depth=1 origin +3c90138d466d43fb80bef36f70b36068a719b549:refs/remotes/pull/1/merge
2026-12-12T22:35:16.5381899Z From https://github.com/chussenot/stexo
2026-12-12T22:35:16.5384698Z  * [new ref]         3c90138d466d43fb80bef36f70b36068a719b549 -> pull/1/merge
2026-12-12T22:35:16.5388969Z ##[endgroup]
2026-12-12T22:35:16.5390351Z ##[group]Determining the checkout info
2026-12-12T22:35:16.5392327Z ##[endgroup]
2026-12-12T22:35:16.5393371Z [command]/usr/bin/git sparse-checkout disable
2026-12-12T22:35:16.5440653Z [command]/usr/bin/git config --local --unset-all extensions.worktreeConfig
2026-12-12T22:35:16.5474642Z ##[group]Checking out the ref
2026-12-12T22:35:16.5477466Z [command]/usr/bin/git checkout --progress --force refs/remotes/pull/1/merge
2026-12-12T22:35:16.5570461Z Note: switching to 'refs/remotes/pull/1/merge'.
2026-12-12T22:35:16.5571653Z 
2026-12-12T22:35:16.5572394Z You are in 'detached HEAD' state. You can look around, make experimental
2026-12-12T22:35:16.5574127Z changes and commit them, and you can discard any commits you make in this
2026-12-12T22:35:16.5575681Z state without impacting any branches by switching back to a branch.
2026-12-12T22:35:16.5576529Z 
2026-12-12T22:35:16.5577109Z If you want to create a new branch to retain commits you create, you may
2026-12-12T22:35:16.5578529Z do so (now or later) by using -c with the switch command. Example:
2026-12-12T22:35:16.5579284Z 
2026-12-12T22:35:16.5579712Z   git switch -c <new-branch-name>
2026-12-12T22:35:16.5580295Z 
2026-12-12T22:35:16.5581077Z Or undo this operation with:
2026-12-12T22:35:16.5581922Z 
2026-12-12T22:35:16.5582545Z   git switch -
2026-12-12T22:35:16.5583303Z 
2026-12-12T22:35:16.5584412Z Turn off this advice by setting config variable advice.detachedHead to false
2026-12-12T22:35:16.5586047Z 
2026-12-12T22:35:16.5587932Z HEAD is now at 3c90138 Merge 005eaaa78ee98b1b2f61b6ff58d7e5bf09fdff3d into efb028265bf102cbc0c0bd80bf1f40524b574d96
2026-12-12T22:35:16.5595258Z ##[endgroup]
2026-12-12T22:35:16.5641225Z [command]/usr/bin/git log -1 --format=%H
2026-12-12T22:35:16.5667556Z 3c90138d466d43fb80bef36f70b36068a719b549
2026-12-12T22:35:16.6080823Z ##[group]Run Swatinem/rust-cache@eedcf2fb1c22f010a0eb66b92f378c110977f266
2026-12-12T22:35:16.6082422Z with:
2026-12-12T22:35:16.6083135Z   prefix-key: v0-rust
2026-12-12T22:35:16.6083960Z   add-job-id-key: true
2026-12-12T22:35:16.6084831Z   add-rust-environment-hash-key: true
2026-12-12T22:35:16.6085828Z   cache-targets: true
2026-12-12T22:35:16.6086652Z   cache-all-crates: false
2026-12-12T22:35:16.6087543Z   cache-workspace-crates: false
2026-12-12T22:35:16.6088449Z   save-if: true
2026-12-12T22:35:16.6089216Z   cache-provider: github
2026-12-12T22:35:16.6090050Z   cache-bin: true
2026-12-12T22:35:16.6090823Z   lookup-only: false
2026-12-12T22:35:16.6091805Z   cmd-format: {0}
2026-12-12T22:35:16.6092547Z env:
2026-12-12T22:35:16.6093263Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:16.6094100Z ##[endgroup]
2026-12-12T22:35:18.8694780Z ##[group]Cache Configuration
2026-12-12T22:35:18.8695383Z Cache Provider:
2026-12-12T22:35:18.8695802Z     github
2026-12-12T22:35:18.8696154Z Workspaces:
2026-12-12T22:35:18.8696536Z     /home/runner/work/stexo/stexo
2026-12-12T22:35:18.8696880Z Cache Paths:
2026-12-12T22:35:18.8697172Z     /home/runner/.cargo/bin
2026-12-12T22:35:18.8697523Z     /home/runner/.cargo/.crates.toml
2026-12-12T22:35:18.8697902Z     /home/runner/.cargo/.crates2.json
2026-12-12T22:35:18.8698314Z     /home/runner/.cargo/registry
2026-12-12T22:35:18.8698637Z     /home/runner/.cargo/git
2026-12-12T22:35:18.8698979Z     /home/runner/work/stexo/stexo/target
2026-12-12T22:35:18.8699351Z Restore Key:
2026-12-12T22:35:18.8701547Z     v0-rust-test-Linux-x64-384145ca
2026-12-12T22:35:18.8702115Z Cache Key:
2026-12-12T22:35:18.8702522Z     v0-rust-test-Linux-x64-384145ca-db269fe2
2026-12-12T22:35:18.8702955Z .. Prefix:
2026-12-12T22:35:18.8703299Z   - v0-rust-test-Linux-x64
2026-12-12T22:35:18.8703688Z .. Environment considered:
2026-12-12T22:35:18.8704014Z   - Rust Versions:
2026-12-12T22:35:18.8704479Z     - 1.100.1 x86_64-unknown-linux-gnu 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf
2026-12-12T22:35:18.8705692Z   - CARGO_INCREMENTAL
2026-12-12T22:35:18.8706048Z   - CARGO_TERM_COLOR
2026-12-12T22:35:18.8706371Z .. Lockfiles considered:
2026-12-12T22:35:18.8706731Z   - /home/runner/work/stexo/stexo/Cargo.toml
2026-12-12T22:35:18.8707503Z ##[endgroup]
2026-12-12T22:35:18.8707723Z 
2026-12-12T22:35:18.8707886Z ... Restoring cache ...
2026-12-12T22:35:19.1745879Z Cache hit for: v0-rust-test-Linux-x64-384145ca-db269fe2
2026-12-12T22:35:20.4428144Z Received 8388608 of 45195230 (18.6%), 8.0 MBs/sec
2026-12-12T22:35:20.7255454Z Received 45195230 of 45195230 (100.0%), 33.6 MBs/sec
2026-12-12T22:35:20.7256075Z Cache Size: ~43 MB (45195230 B)
2026-12-12T22:35:20.7364174Z [command]/usr/bin/tar -xf /home/runner/work/_temp/e8f23835-4c1b-4157-9562-c300b2713c02/cache.tzst -P -C /home/runner/work/stexo/stexo --use-compress-program unzstd
2026-12-12T22:35:20.9976009Z Cache restored successfully
2026-12-12T22:35:21.0000460Z Restored from cache key "v0-rust-test-Linux-x64-384145ca-db269fe2" full match: true.
2026-12-12T22:35:21.0149667Z ##[group]Run cargo test
2026-12-12T22:35:21.0149971Z [36;1mcargo test[0m
2026-12-12T22:35:21.0186882Z shell: /usr/bin/bash -e {0}
2026-12-12T22:35:21.0187126Z env:
2026-12-12T22:35:21.0187328Z   CARGO_TERM_COLOR: always
2026-12-12T22:35:21.0187547Z   CACHE_ON_FAILURE: false
2026-12-12T22:35:21.0187747Z   CARGO_INCREMENTAL: 0
2026-12-12T22:35:21.0187945Z ##[endgroup]
2026-12-12T22:35:21.3887292Z [1m[92m    Updating[0m crates.io index
2026-12-12T22:35:21.7312823Z [1m[92m     Locking[0m 68 packages to highest compatible versions
2026-12-12T22:35:22.1482202Z [1m[92m   Compiling[0m stexo v0.1.0 (/home/runner/work/stexo/stexo)
2026-12-12T22:35:28.0079492Z [1m[33mwarning[0m[1m: field `description` is never read[0m
2026-12-12T22:35:28.0082129Z   [1m[94m--> [0msrc/definition/loader.rs:22:9
2026-12-12T22:35:28.0082838Z    [1m[94m|[0m
2026-12-12T22:35:28.0083451Z [1m[94m18[0m [1m[94m|[0m pub struct FactoryYaml {
2026-12-12T22:35:28.0084241Z    [1m[94m|[0m            [1m[94m-----------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:28.0084820Z [1m[94m...[0m
2026-12-12T22:35:28.0085342Z [1m[94m22[0m [1m[94m|[0m     pub description: Option<String>,
2026-12-12T22:35:28.0085962Z    [1m[94m|[0m         [1m[33m^^^^^^^^^^^[0m
2026-12-12T22:35:28.0086462Z    [1m[94m|[0m
2026-12-12T22:35:28.0087303Z    [1m[94m= [0m[1mnote[0m: `FactoryYaml` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:28.0088347Z    [1m[94m= [0m[1mnote[0m: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default
2026-12-12T22:35:28.0088854Z 
2026-12-12T22:35:28.0089292Z [1m[33mwarning[0m[1m: field `start` is never read[0m
2026-12-12T22:35:28.0089896Z   [1m[94m--> [0msrc/definition/loader.rs:53:9
2026-12-12T22:35:28.0090399Z    [1m[94m|[0m
2026-12-12T22:35:28.0091035Z [1m[94m49[0m [1m[94m|[0m pub struct Blueprint {
2026-12-12T22:35:28.0091760Z    [1m[94m|[0m            [1m[94m---------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:28.0092339Z [1m[94m...[0m
2026-12-12T22:35:28.0092901Z [1m[94m53[0m [1m[94m|[0m     pub start: Option<Start>,
2026-12-12T22:35:28.0093527Z    [1m[94m|[0m         [1m[33m^^^^^[0m
2026-12-12T22:35:28.0094001Z    [1m[94m|[0m
2026-12-12T22:35:28.0094969Z    [1m[94m= [0m[1mnote[0m: `Blueprint` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:28.0121389Z 
2026-12-12T22:35:28.0132445Z [1m[33mwarning[0m[1m: field `to` is never read[0m
2026-12-12T22:35:28.0133302Z   [1m[94m--> [0msrc/definition/loader.rs:60:9
2026-12-12T22:35:28.0161877Z    [1m[94m|[0m
2026-12-12T22:35:28.0178171Z [1m[94m59[0m [1m[94m|[0m pub struct Start {
2026-12-12T22:35:28.0179043Z    [1m[94m|[0m            [1m[94m-----[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:28.0179740Z [1m[94m60[0m [1m[94m|[0m     pub to: String,
2026-12-12T22:35:28.0181103Z    [1m[94m|[0m         [1m[33m^^[0m
2026-12-12T22:35:28.0181675Z    [1m[94m|[0m
2026-12-12T22:35:28.0182542Z    [1m[94m= [0m[1mnote[0m: `Start` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:28.0183289Z 
2026-12-12T22:35:28.0183719Z [1m[33mwarning[0m[1m: field `description` is never read[0m
2026-12-12T22:35:28.0184392Z   [1m[94m--> [0msrc/definition/loader.rs:94:9
2026-12-12T22:35:28.0184942Z    [1m[94m|[0m
2026-12-12T22:35:28.0185489Z [1m[94m92[0m [1m[94m|[0m pub struct WorkerFrontmatter {
2026-12-12T22:35:28.0186295Z    [1m[94m|[0m            [1m[94m-----------------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:28.0187028Z [1m[94m93[0m [1m[94m|[0m     #[serde(default)]
2026-12-12T22:35:28.0187703Z [1m[94m94[0m [1m[94m|[0m     pub description: Option<String>,
2026-12-12T22:35:28.0188366Z    [1m[94m|[0m         [1m[33m^^^^^^^^^^^[0m
2026-12-12T22:35:28.0189226Z    [1m[94m|[0m
2026-12-12T22:35:28.0190181Z    [1m[94m= [0m[1mnote[0m: `WorkerFrontmatter` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis
2026-12-12T22:35:28.0191164Z 
2026-12-12T22:35:28.0191633Z [1m[33mwarning[0m[1m: field `plan_json` is never read[0m
2026-12-12T22:35:28.0192316Z   [1m[94m--> [0msrc/execution/workspace.rs:25:9
2026-12-12T22:35:28.0192897Z    [1m[94m|[0m
2026-12-12T22:35:28.0193419Z [1m[94m22[0m [1m[94m|[0m pub struct Workspace {
2026-12-12T22:35:28.0194138Z    [1m[94m|[0m            [1m[94m---------[0m [1m[94mfield in this struct[0m
2026-12-12T22:35:28.0195732Z [1m[94m...[0m
2026-12-12T22:35:28.0196281Z [1m[94m25[0m [1m[94m|[0m     pub plan_json: PathBuf,
2026-12-12T22:35:28.0196890Z    [1m[94m|[0m         [1m[33m^^^^^^^^^[0m
2026-12-12T22:35:28.0197298Z 
2026-12-12T22:35:28.8504247Z [1m[33mwarning[0m: `stexo` (bin "stexo" test) generated 5 warnings
2026-12-12T22:35:28.8950660Z [1m[33mwarning[0m: `stexo` (bin "stexo") generated 5 warnings (5 duplicates)
2026-12-12T22:35:28.8955357Z [1m[92m    Finished[0m `test` profile [unoptimized + debuginfo] target(s) in 7.86s
2026-12-12T22:35:28.9137236Z [1m[92m     Running[0m unittests src/main.rs (target/debug/build/stexo/570829e5ba29a606/out/stexo-570829e5ba29a606)
2026-12-12T22:35:28.9155285Z 
2026-12-12T22:35:28.9155625Z running 15 tests
2026-12-12T22:35:28.9164455Z test cmd::hello::tests::greeting_contains_the_name ... ok
2026-12-12T22:35:28.9165260Z test cmd::hello::tests::greeting_defaults_to_world ... ok
2026-12-12T22:35:28.9166206Z test definition::loader::tests::frontmatter_rejects_non_frontmatter ... ok
2026-12-12T22:35:28.9167082Z test definition::loader::tests::factory_yaml_parses_minimal ... ok
2026-12-12T22:35:28.9167745Z test definition::loader::tests::prompt_is_inline_or_file ... ok
2026-12-12T22:35:28.9168293Z test definition::validation::tests::accepts_both_known_versions ... ok
2026-12-12T22:35:28.9168812Z test definition::loader::tests::frontmatter_split ... ok
2026-12-12T22:35:28.9169283Z test definition::validation::tests::rejects_empty_name ... ok
2026-12-12T22:35:28.9169779Z test definition::validation::tests::rejects_unknown_schema_version ... ok
2026-12-12T22:35:28.9170310Z test execution::harness::tests::display_quotes_arguments_with_spaces ... ok
2026-12-12T22:35:28.9172767Z test execution::harness::tests::claude_code_command_carries_model_instructions_and_prompt ... ok
2026-12-12T22:35:28.9173544Z test execution::workspace::tests::copy_skills_copies_worker_and_factory_scope ... ok
2026-12-12T22:35:28.9174231Z test execution::workspace::tests::instructions_md_lists_every_instruction ... ok
2026-12-12T22:35:28.9174904Z test execution::harness::tests::unsupported_harness_is_rejected ... ok
2026-12-12T22:35:28.9175533Z test execution::workspace::tests::run_id_is_timestamped_and_sanitized ... ok
2026-12-12T22:35:28.9175917Z 
2026-12-12T22:35:28.9176254Z test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
2026-12-12T22:35:28.9176962Z 
2026-12-12T22:35:28.9177621Z [1m[92m     Running[0m tests/cli.rs (target/debug/build/stexo/297372e4a918257e/out/cli-297372e4a918257e)
2026-12-12T22:35:28.9186720Z 
2026-12-12T22:35:28.9186884Z running 6 tests
2026-12-12T22:35:28.9205616Z test hello_defaults_to_world ... ok
2026-12-12T22:35:28.9206147Z test hello_prints_greeting ... ok
2026-12-12T22:35:28.9206460Z test hello_json_is_valid ... ok
2026-12-12T22:35:28.9212233Z test completion_bash_is_nonempty ... ok
2026-12-12T22:35:28.9218798Z test version_reports_crate_and_version ... ok
2026-12-12T22:35:28.9219254Z test unknown_subcommand_is_a_usage_error ... ok
2026-12-12T22:35:28.9219535Z 
2026-12-12T22:35:28.9219862Z test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
2026-12-12T22:35:28.9220339Z 
2026-12-12T22:35:28.9222484Z [1m[92m     Running[0m tests/resolve.rs (target/debug/build/stexo/e7f8a8265e23af7d/out/resolve-e7f8a8265e23af7d)
2026-12-12T22:35:28.9231245Z 
2026-12-12T22:35:28.9231933Z running 5 tests
2026-12-12T22:35:28.9261997Z test resolve_missing_factory_fails_with_reason ... ok
2026-12-12T22:35:28.9262459Z test resolve_missing_prompt_file_fails_with_reason ... ok
2026-12-12T22:35:28.9262842Z test resolve_stage_prints_readable_plan ... ok
2026-12-12T22:35:28.9263183Z test resolve_json_is_structured ... ok
2026-12-12T22:35:28.9266348Z test resolve_unknown_stage_fails_with_reason ... ok
2026-12-12T22:35:28.9266653Z 
2026-12-12T22:35:28.9266860Z test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
2026-12-12T22:35:28.9267147Z 
2026-12-12T22:35:28.9269362Z [1m[92m     Running[0m tests/run.rs (target/debug/build/stexo/3fe3df7af0e81339/out/run-3fe3df7af0e81339)
2026-12-12T22:35:28.9278484Z 
2026-12-12T22:35:28.9278641Z running 5 tests
2026-12-12T22:35:28.9312694Z test run_json_prints_the_result_with_repo_and_ref ... ok
2026-12-12T22:35:28.9313513Z test dry_run_prepares_workspace_and_prints_command ... ok
2026-12-12T22:35:28.9327033Z test run_reports_agent_failure ... ok
2026-12-12T22:35:28.9327661Z test run_invokes_the_harness_and_records_the_transcript ... ok
2026-12-12T22:35:28.9329555Z test run_unknown_stage_fails_with_reason ... ok
2026-12-12T22:35:28.9329853Z 
2026-12-12T22:35:28.9330176Z test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
2026-12-12T22:35:28.9330610Z 
2026-12-12T22:35:28.9499148Z Post job cleanup.
2026-12-12T22:35:29.0573159Z Cache up-to-date.
2026-12-12T22:35:29.0721698Z Post job cleanup.
2026-12-12T22:35:29.1507838Z [command]/usr/bin/git version
2026-12-12T22:35:29.1552652Z git version 2.56.1
2026-12-12T22:35:29.1582856Z Temporarily overriding HOME='/home/runner/work/_temp/32361e8a-91c7-4985-a396-b8d1466f0334' before making global git config changes
2026-12-12T22:35:29.1584001Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:35:29.1588214Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:35:29.1628324Z Removing SSH command configuration
2026-12-12T22:35:29.1634809Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:35:29.1678359Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:35:29.1977161Z Removing HTTP extra header
2026-12-12T22:35:29.1982913Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:35:29.2039452Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:35:29.2403834Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:35:29.2404752Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:35:29.2437661Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:29.2438303Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:29.2438861Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:29.2439341Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:29.2452558Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:35:29.2485401Z /home/runner/work/_temp/git-credentials-8959a0ca-4854-4398-9e19-0ba18c14d88d.config
2026-12-12T22:35:29.2494013Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-8959a0ca\-4854\-4398\-9e19\-0ba18c14d88d\.config
2026-12-12T22:35:29.2566176Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:35:29.2613947Z /home/runner/work/_temp/git-credentials-8959a0ca-4854-4398-9e19-0ba18c14d88d.config
2026-12-12T22:35:29.2623752Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-8959a0ca\-4854\-4398\-9e19\-0ba18c14d88d\.config
2026-12-12T22:35:29.2653918Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:35:29.2681684Z /github/runner_temp/git-credentials-8959a0ca-4854-4398-9e19-0ba18c14d88d.config
2026-12-12T22:35:29.2691289Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-8959a0ca\-4854\-4398\-9e19\-0ba18c14d88d\.config
2026-12-12T22:35:29.2731204Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:35:29.2779278Z /github/runner_temp/git-credentials-8959a0ca-4854-4398-9e19-0ba18c14d88d.config
2026-12-12T22:35:29.2789178Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-8959a0ca\-4854\-4398\-9e19\-0ba18c14d88d\.config
2026-12-12T22:35:29.2830478Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:35:29.3102255Z Removing credentials config '/home/runner/work/_temp/git-credentials-8959a0ca-4854-4398-9e19-0ba18c14d88d.config'
2026-12-12T22:35:29.3289448Z Cleaning up orphan processes
```

## job notify — none
```
﻿<?xml version="1.0" encoding="utf-8"?><Error><Code>BlobNotFound</Code><Message>The specified blob does not exist.
RequestId:9ef57851-901e-0054-0289-8a7e2f000000
Time:2026-12-12T22:35:39.8653301Z</Message></Error>```
