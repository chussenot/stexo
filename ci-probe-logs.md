# CI probe logs — run 49034477145 (event push)

## job docs — failure
```
2026-12-12T22:28:36.5226038Z   CARGO_INCREMENTAL: 0
2026-12-12T22:28:36.5226282Z ##[endgroup]
2026-12-12T22:28:37.4229495Z [1m[92m    Updating[0m crates.io index
2026-12-12T22:28:37.5830224Z [1m[92m     Locking[0m 68 packages to highest compatible versions
2026-12-12T22:28:37.5944841Z [1m[92m Downloading[0m crates ...
2026-12-12T22:28:37.6313203Z [1m[92m  Downloaded[0m anstyle-query v1.1.6
2026-12-12T22:28:37.6338596Z [1m[92m  Downloaded[0m unsafe-libyaml v0.2.11
2026-12-12T22:28:37.6405818Z [1m[92m  Downloaded[0m equivalent v1.0.3
2026-12-12T22:28:37.6436194Z [1m[92m  Downloaded[0m serde v1.0.230
2026-12-12T22:28:37.6505715Z [1m[92m  Downloaded[0m strsim v0.11.1
2026-12-12T22:28:37.6513967Z [1m[92m  Downloaded[0m zmij v1.0.23
2026-12-12T22:28:37.6541548Z [1m[92m  Downloaded[0m serde_yaml v0.9.34+deprecated
2026-12-12T22:28:37.6548970Z [1m[92m  Downloaded[0m heck v0.5.0
2026-12-12T22:28:37.6561129Z [1m[92m  Downloaded[0m hashbrown v0.17.2
2026-12-12T22:28:37.6584698Z [1m[92m  Downloaded[0m iana-time-zone v0.1.65
2026-12-12T22:28:37.6598029Z [1m[92m  Downloaded[0m clap v4.6.10
2026-12-12T22:28:37.6645023Z [1m[92m  Downloaded[0m anstyle v1.0.15
2026-12-12T22:28:37.6652998Z [1m[92m  Downloaded[0m serde_core v1.0.230
2026-12-12T22:28:37.6668552Z [1m[92m  Downloaded[0m serde_json v1.0.157
2026-12-12T22:28:37.6702300Z [1m[92m  Downloaded[0m clap_lex v1.1.2
2026-12-12T22:28:37.6707406Z [1m[92m  Downloaded[0m quote v1.0.47
2026-12-12T22:28:37.6717933Z [1m[92m  Downloaded[0m syn v3.0.10
2026-12-12T22:28:37.6774000Z [1m[92m  Downloaded[0m unicode-ident v1.0.27
2026-12-12T22:28:37.6785876Z [1m[92m  Downloaded[0m anstyle-parse v1.0.1
2026-12-12T22:28:37.6793521Z [1m[92m  Downloaded[0m ryu v1.0.23
2026-12-12T22:28:37.6806601Z [1m[92m  Downloaded[0m anstream v1.0.1
2026-12-12T22:28:37.6816035Z [1m[92m  Downloaded[0m is_terminal_polyfill v1.70.2
2026-12-12T22:28:37.6821053Z [1m[92m  Downloaded[0m itoa v1.0.19
2026-12-12T22:28:37.6826890Z [1m[92m  Downloaded[0m autocfg v1.5.1
2026-12-12T22:28:37.6833920Z [1m[92m  Downloaded[0m clap_derive v4.6.9
2026-12-12T22:28:37.6843865Z [1m[92m  Downloaded[0m clap_complete v4.6.12
2026-12-12T22:28:37.6857170Z [1m[92m  Downloaded[0m serde_derive v1.0.230
2026-12-12T22:28:37.6870019Z [1m[92m  Downloaded[0m num-traits v0.2.19
2026-12-12T22:28:37.6880798Z [1m[92m  Downloaded[0m chrono v0.4.46
2026-12-12T22:28:37.6916431Z [1m[92m  Downloaded[0m clap_builder v4.6.10
2026-12-12T22:28:37.6946335Z [1m[92m  Downloaded[0m memchr v2.8.4
2026-12-12T22:28:37.6972564Z [1m[92m  Downloaded[0m anyhow v1.0.105
2026-12-12T22:28:37.6987936Z [1m[92m  Downloaded[0m indexmap v2.15.0
2026-12-12T22:28:37.7008456Z [1m[92m  Downloaded[0m proc-macro2 v1.0.107
2026-12-12T22:28:37.7021366Z [1m[92m  Downloaded[0m colorchoice v1.0.6
2026-12-12T22:28:37.7025747Z [1m[92m  Downloaded[0m utf8parse v0.2.2
2026-12-12T22:28:37.8511750Z [1m[92m   Compiling[0m proc-macro2 v1.0.107
2026-12-12T22:28:37.8512280Z [1m[92m   Compiling[0m unicode-ident v1.0.27
2026-12-12T22:28:37.8512812Z [1m[92m   Compiling[0m quote v1.0.47
2026-12-12T22:28:37.8513190Z [1m[92m   Compiling[0m autocfg v1.5.1
2026-12-12T22:28:40.3755120Z [1m[92m   Compiling[0m serde_core v1.0.230
2026-12-12T22:28:40.3944966Z [1m[92m   Compiling[0m num-traits v0.2.19
2026-12-12T22:28:42.3631693Z [1m[92m   Compiling[0m utf8parse v0.2.2
2026-12-12T22:28:42.3862358Z [1m[92m   Compiling[0m colorchoice v1.0.6
2026-12-12T22:28:42.3995760Z [1m[92m   Compiling[0m anstyle-parse v1.0.1
2026-12-12T22:28:42.4117140Z [1m[92m   Compiling[0m anstyle-query v1.1.6
2026-12-12T22:28:42.4329585Z [1m[92m   Compiling[0m anstyle v1.0.15
2026-12-12T22:28:42.4786639Z [1m[92m   Compiling[0m is_terminal_polyfill v1.70.2
2026-12-12T22:28:42.5362999Z [1m[92m   Compiling[0m anstream v1.0.1
2026-12-12T22:28:42.7033119Z [1m[92m   Compiling[0m iana-time-zone v0.1.65
2026-12-12T22:28:42.8438583Z [1m[92m   Compiling[0m serde v1.0.230
2026-12-12T22:28:42.9413943Z [1m[92m   Compiling[0m heck v0.5.0
2026-12-12T22:28:42.9856338Z [1m[92m   Compiling[0m zmij v1.0.23
2026-12-12T22:28:43.0404245Z [1m[92m   Compiling[0m strsim v0.11.1
2026-12-12T22:28:43.0670504Z [1m[92m   Compiling[0m clap_lex v1.1.2
2026-12-12T22:28:43.1901936Z [1m[92m   Compiling[0m clap_builder v4.6.10
2026-12-12T22:28:43.3601940Z [1m[92m   Compiling[0m chrono v0.4.46
2026-12-12T22:28:43.4264862Z [1m[92m   Compiling[0m syn v3.0.10
2026-12-12T22:28:44.0218351Z [1m[92m   Compiling[0m hashbrown v0.17.2
2026-12-12T22:28:44.4782658Z [1m[92m   Compiling[0m itoa v1.0.19
2026-12-12T22:28:44.5791827Z [1m[92m   Compiling[0m serde_json v1.0.157
2026-12-12T22:28:44.6691903Z [1m[92m   Compiling[0m equivalent v1.0.3
2026-12-12T22:28:44.6935643Z [1m[92m   Compiling[0m anyhow v1.0.105
2026-12-12T22:28:44.7572268Z [1m[92m   Compiling[0m stexo v0.1.0 (/home/runner/work/stexo/stexo)
2026-12-12T22:28:44.8517688Z [1m[92m   Compiling[0m indexmap v2.15.0
2026-12-12T22:28:45.2521604Z [1m[92m   Compiling[0m unsafe-libyaml v0.2.11
2026-12-12T22:28:45.4247249Z [1m[92m   Compiling[0m ryu v1.0.23
2026-12-12T22:28:45.5203635Z [1m[92m   Compiling[0m memchr v2.8.4
2026-12-12T22:28:45.9981787Z [1m[92m   Compiling[0m clap_derive v4.6.9
2026-12-12T22:28:46.0992023Z [1m[92m   Compiling[0m serde_derive v1.0.230
2026-12-12T22:28:47.0311395Z [1m[92m   Compiling[0m clap v4.6.10
2026-12-12T22:28:47.0436223Z [1m[92m   Compiling[0m clap_complete v4.6.12
2026-12-12T22:28:47.7289342Z [1m[92m   Compiling[0m serde_yaml v0.9.34+deprecated
2026-12-12T22:28:48.4933365Z [1m[91merror[0m[1m: unknown start of token: \u{0}[0m
2026-12-12T22:28:48.4933941Z   [1m[94m--> [0msrc/cmd/completion.rs:13:1
2026-12-12T22:28:48.4941349Z    [1m[94m|[0m
2026-12-12T22:28:48.4941676Z [1m[94m13[0m [1m[94m|[0m ␀␀
2026-12-12T22:28:48.4942197Z    [1m[94m|[0m [1m[91m^^[0m
2026-12-12T22:28:48.4942456Z    [1m[94m|[0m
2026-12-12T22:28:48.4942990Z    [1m[94m= [0m[1mhelp[0m: source files must contain UTF-8 encoded text, unexpected null bytes might occur when a different encoding is used
2026-12-12T22:28:48.4943572Z    [1m[94m= [0m[1mnote[0m: character appears once more
2026-12-12T22:28:48.4943777Z 
2026-12-12T22:28:48.4943955Z [1m[91merror[0m[1m: unknown start of token: \u{0}[0m
2026-12-12T22:28:48.4944302Z   [1m[94m--> [0msrc/cmd/hello.rs:45:1
2026-12-12T22:28:48.4944563Z    [1m[94m|[0m
2026-12-12T22:28:48.4944793Z [1m[94m45[0m [1m[94m|[0m ␀␀
2026-12-12T22:28:48.4945075Z    [1m[94m|[0m [1m[91m^^[0m
2026-12-12T22:28:48.4945359Z    [1m[94m|[0m
2026-12-12T22:28:48.4945842Z    [1m[94m= [0m[1mhelp[0m: source files must contain UTF-8 encoded text, unexpected null bytes might occur when a different encoding is used
2026-12-12T22:28:48.4946391Z    [1m[94m= [0m[1mnote[0m: character appears once more
2026-12-12T22:28:48.4946594Z 
2026-12-12T22:28:49.0354987Z [1m[91merror[E0382][0m[1m: borrow of moved value: `worker_id`[0m
2026-12-12T22:28:49.0355680Z    [1m[94m--> [0msrc/definition/resolver.rs:120:48
2026-12-12T22:28:49.0356027Z     [1m[94m|[0m
2026-12-12T22:28:49.0356416Z [1m[94m 55[0m [1m[94m|[0m     let worker_id = stage
2026-12-12T22:28:49.0361709Z     [1m[94m|[0m         [1m[94m---------[0m [1m[94mmove occurs because `worker_id` has type `std::string::String`, which does not implement the `Copy` trait[0m
2026-12-12T22:28:49.0362326Z [1m[94m...[0m
2026-12-12T22:28:49.0362686Z [1m[94m113[0m [1m[94m|[0m         worker_id,
2026-12-12T22:28:49.0363068Z     [1m[94m|[0m         [1m[94m---------[0m [1m[94mvalue moved here[0m
2026-12-12T22:28:49.0363429Z [1m[94m...[0m
2026-12-12T22:28:49.0364122Z [1m[94m120[0m [1m[94m|[0m         skills: loader::list_skills(&def.root, &worker_id),
2026-12-12T22:28:49.0364651Z     [1m[94m|[0m                                                [1m[91m^^^^^^^^^^[0m [1m[91mvalue borrowed here after move[0m
2026-12-12T22:28:49.0365102Z     [1m[94m|[0m
2026-12-12T22:28:49.0365427Z     [1m[94m= [0m[1mnote[0m: borrow occurs due to deref coercion to `str`
2026-12-12T22:28:49.0365905Z [1m[96mhelp[0m: consider cloning the value if the performance cost is acceptable
2026-12-12T22:28:49.0366253Z     [1m[94m|[0m
2026-12-12T22:28:49.0366544Z [1m[94m113[0m [1m[94m| [0m        worker_id[92m: worker_id.clone()[0m,
2026-12-12T22:28:49.0366946Z     [1m[94m|[0m                  [92m+++++++++++++++++++[0m
2026-12-12T22:28:49.0367152Z 
2026-12-12T22:28:49.0487616Z [1mFor more information about this error, try `rustc --explain E0382`.[0m
2026-12-12T22:28:49.0527968Z [1m[91merror[0m: could not compile `stexo` (bin "stexo") due to 3 previous errors
2026-12-12T22:28:49.0696041Z ##[error]Process completed with exit code 101.
2026-12-12T22:28:49.0828606Z Post job cleanup.
2026-12-12T22:28:49.1514738Z [command]/usr/bin/git version
2026-12-12T22:28:49.1544735Z git version 2.56.1
2026-12-12T22:28:49.1572712Z Temporarily overriding HOME='/home/runner/work/_temp/5d11c7dd-03e9-4fbb-9c7f-1c14ac48ec16' before making global git config changes
2026-12-12T22:28:49.1573512Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:28:49.1576797Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:28:49.1603475Z Removing SSH command configuration
2026-12-12T22:28:49.1608760Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:28:49.1633746Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:28:49.1824572Z Removing HTTP extra header
2026-12-12T22:28:49.1829135Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:28:49.1863181Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:28:49.2046485Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:28:49.2059266Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:28:49.2070298Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:28:49.2070873Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:28:49.2071263Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:28:49.2071555Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:28:49.2078977Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:28:49.2094289Z /home/runner/work/_temp/git-credentials-1f593aac-b50e-4ddb-b14d-5623ba44f4ad.config
2026-12-12T22:28:49.2102558Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-1f593aac\-b50e\-4ddb\-b14d\-5623ba44f4ad\.config
2026-12-12T22:28:49.2134948Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:28:49.2150666Z /home/runner/work/_temp/git-credentials-1f593aac-b50e-4ddb-b14d-5623ba44f4ad.config
2026-12-12T22:28:49.2166504Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-1f593aac\-b50e\-4ddb\-b14d\-5623ba44f4ad\.config
2026-12-12T22:28:49.2189652Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:28:49.2208231Z /github/runner_temp/git-credentials-1f593aac-b50e-4ddb-b14d-5623ba44f4ad.config
2026-12-12T22:28:49.2214072Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-1f593aac\-b50e\-4ddb\-b14d\-5623ba44f4ad\.config
2026-12-12T22:28:49.2235287Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:28:49.2249217Z /github/runner_temp/git-credentials-1f593aac-b50e-4ddb-b14d-5623ba44f4ad.config
2026-12-12T22:28:49.2253625Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-1f593aac\-b50e\-4ddb\-b14d\-5623ba44f4ad\.config
2026-12-12T22:28:49.2274114Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:28:49.2444275Z Removing credentials config '/home/runner/work/_temp/git-credentials-1f593aac-b50e-4ddb-b14d-5623ba44f4ad.config'
2026-12-12T22:28:49.2557002Z Cleaning up orphan processes
```

## job test — failure
```
2026-12-12T22:28:35.5767790Z ##[endgroup]
2026-12-12T22:28:36.4264843Z [1m[92m    Updating[0m crates.io index
2026-12-12T22:28:36.6018078Z [1m[92m     Locking[0m 68 packages to highest compatible versions
2026-12-12T22:28:36.6137880Z [1m[92m Downloading[0m crates ...
2026-12-12T22:28:36.6378700Z [1m[92m  Downloaded[0m indexmap v2.15.0
2026-12-12T22:28:36.6413518Z [1m[92m  Downloaded[0m serde_yaml v0.9.34+deprecated
2026-12-12T22:28:36.6430954Z [1m[92m  Downloaded[0m autocfg v1.5.1
2026-12-12T22:28:36.6438815Z [1m[92m  Downloaded[0m clap_derive v4.6.9
2026-12-12T22:28:36.6451048Z [1m[92m  Downloaded[0m clap_lex v1.1.2
2026-12-12T22:28:36.6458184Z [1m[92m  Downloaded[0m heck v0.5.0
2026-12-12T22:28:36.6466131Z [1m[92m  Downloaded[0m is_terminal_polyfill v1.70.2
2026-12-12T22:28:36.6472388Z [1m[92m  Downloaded[0m anstyle v1.0.15
2026-12-12T22:28:36.6481164Z [1m[92m  Downloaded[0m itoa v1.0.19
2026-12-12T22:28:36.6487349Z [1m[92m  Downloaded[0m clap v4.6.10
2026-12-12T22:28:36.6530991Z [1m[92m  Downloaded[0m serde_derive v1.0.230
2026-12-12T22:28:36.6543958Z [1m[92m  Downloaded[0m anstream v1.0.1
2026-12-12T22:28:36.6552869Z [1m[92m  Downloaded[0m serde_core v1.0.230
2026-12-12T22:28:36.6565698Z [1m[92m  Downloaded[0m memchr v2.8.4
2026-12-12T22:28:36.6591097Z [1m[92m  Downloaded[0m utf8parse v0.2.2
2026-12-12T22:28:36.6595349Z [1m[92m  Downloaded[0m zmij v1.0.23
2026-12-12T22:28:36.6603369Z [1m[92m  Downloaded[0m strsim v0.11.1
2026-12-12T22:28:36.6608324Z [1m[92m  Downloaded[0m equivalent v1.0.3
2026-12-12T22:28:36.6613006Z [1m[92m  Downloaded[0m anstyle-query v1.1.6
2026-12-12T22:28:36.6617913Z [1m[92m  Downloaded[0m colorchoice v1.0.6
2026-12-12T22:28:36.6622147Z [1m[92m  Downloaded[0m quote v1.0.47
2026-12-12T22:28:36.6632817Z [1m[92m  Downloaded[0m anstyle-parse v1.0.1
2026-12-12T22:28:36.6641640Z [1m[92m  Downloaded[0m iana-time-zone v0.1.65
2026-12-12T22:28:36.6654963Z [1m[92m  Downloaded[0m num-traits v0.2.19
2026-12-12T22:28:36.6666496Z [1m[92m  Downloaded[0m ryu v1.0.23
2026-12-12T22:28:36.6679864Z [1m[92m  Downloaded[0m clap_complete v4.6.12
2026-12-12T22:28:36.6693300Z [1m[92m  Downloaded[0m unicode-ident v1.0.27
2026-12-12T22:28:36.6705324Z [1m[92m  Downloaded[0m unsafe-libyaml v0.2.11
2026-12-12T22:28:36.6719103Z [1m[92m  Downloaded[0m anyhow v1.0.105
2026-12-12T22:28:36.6735043Z [1m[92m  Downloaded[0m serde v1.0.230
2026-12-12T22:28:36.6751260Z [1m[92m  Downloaded[0m proc-macro2 v1.0.107
2026-12-12T22:28:36.6764495Z [1m[92m  Downloaded[0m serde_json v1.0.157
2026-12-12T22:28:36.6798676Z [1m[92m  Downloaded[0m hashbrown v0.17.2
2026-12-12T22:28:36.6826195Z [1m[92m  Downloaded[0m chrono v0.4.46
2026-12-12T22:28:36.6863038Z [1m[92m  Downloaded[0m clap_builder v4.6.10
2026-12-12T22:28:36.6890832Z [1m[92m  Downloaded[0m syn v3.0.10
2026-12-12T22:28:36.8699830Z [1m[92m   Compiling[0m proc-macro2 v1.0.107
2026-12-12T22:28:36.8700226Z [1m[92m   Compiling[0m quote v1.0.47
2026-12-12T22:28:36.8700658Z [1m[92m   Compiling[0m unicode-ident v1.0.27
2026-12-12T22:28:36.8701003Z [1m[92m   Compiling[0m autocfg v1.5.1
2026-12-12T22:28:39.0877480Z [1m[92m   Compiling[0m utf8parse v0.2.2
2026-12-12T22:28:39.1184872Z [1m[92m   Compiling[0m serde_core v1.0.230
2026-12-12T22:28:39.1762999Z [1m[92m   Compiling[0m num-traits v0.2.19
2026-12-12T22:28:40.6744273Z [1m[92m   Compiling[0m anstyle-parse v1.0.1
2026-12-12T22:28:40.6764029Z [1m[92m   Compiling[0m colorchoice v1.0.6
2026-12-12T22:28:40.7060872Z [1m[92m   Compiling[0m is_terminal_polyfill v1.70.2
2026-12-12T22:28:40.7263058Z [1m[92m   Compiling[0m anstyle v1.0.15
2026-12-12T22:28:40.7728595Z [1m[92m   Compiling[0m anstyle-query v1.1.6
2026-12-12T22:28:40.8653133Z [1m[92m   Compiling[0m anstream v1.0.1
2026-12-12T22:28:41.0434126Z [1m[92m   Compiling[0m serde v1.0.230
2026-12-12T22:28:41.1643763Z [1m[92m   Compiling[0m heck v0.5.0
2026-12-12T22:28:41.2613810Z [1m[92m   Compiling[0m iana-time-zone v0.1.65
2026-12-12T22:28:41.3174156Z [1m[92m   Compiling[0m clap_lex v1.1.2
2026-12-12T22:28:41.4539137Z [1m[92m   Compiling[0m zmij v1.0.23
2026-12-12T22:28:41.4920165Z [1m[92m   Compiling[0m strsim v0.11.1
2026-12-12T22:28:41.5571921Z [1m[92m   Compiling[0m syn v3.0.10
2026-12-12T22:28:41.5718937Z [1m[92m   Compiling[0m chrono v0.4.46
2026-12-12T22:28:41.7390011Z [1m[92m   Compiling[0m clap_builder v4.6.10
2026-12-12T22:28:42.5234348Z [1m[92m   Compiling[0m hashbrown v0.17.2
2026-12-12T22:28:42.9922558Z [1m[92m   Compiling[0m itoa v1.0.19
2026-12-12T22:28:43.0072996Z [1m[92m   Compiling[0m anyhow v1.0.105
2026-12-12T22:28:43.1174016Z [1m[92m   Compiling[0m equivalent v1.0.3
2026-12-12T22:28:43.1313641Z [1m[92m   Compiling[0m serde_json v1.0.157
2026-12-12T22:28:43.1414825Z [1m[92m   Compiling[0m indexmap v2.15.0
2026-12-12T22:28:43.2366022Z [1m[92m   Compiling[0m stexo v0.1.0 (/home/runner/work/stexo/stexo)
2026-12-12T22:28:43.7411609Z [1m[92m   Compiling[0m memchr v2.8.4
2026-12-12T22:28:43.7703887Z [1m[92m   Compiling[0m ryu v1.0.23
2026-12-12T22:28:43.8704319Z [1m[92m   Compiling[0m unsafe-libyaml v0.2.11
2026-12-12T22:28:44.2953631Z [1m[92m   Compiling[0m serde_derive v1.0.230
2026-12-12T22:28:44.5894532Z [1m[92m   Compiling[0m clap_derive v4.6.9
2026-12-12T22:28:45.6729412Z [1m[92m   Compiling[0m clap v4.6.10
2026-12-12T22:28:45.6943296Z [1m[92m   Compiling[0m clap_complete v4.6.12
2026-12-12T22:28:46.1003377Z [1m[92m   Compiling[0m serde_yaml v0.9.34+deprecated
2026-12-12T22:28:46.9569169Z [1m[91merror[0m[1m: unknown start of token: \u{0}[0m
2026-12-12T22:28:46.9569607Z   [1m[94m--> [0msrc/cmd/completion.rs:13:1
2026-12-12T22:28:46.9570126Z    [1m[94m|[0m
2026-12-12T22:28:46.9570434Z [1m[94m13[0m [1m[94m|[0m ␀␀
2026-12-12T22:28:46.9570838Z    [1m[94m|[0m [1m[91m^^[0m
2026-12-12T22:28:46.9571090Z    [1m[94m|[0m
2026-12-12T22:28:46.9571604Z    [1m[94m= [0m[1mhelp[0m: source files must contain UTF-8 encoded text, unexpected null bytes might occur when a different encoding is used
2026-12-12T22:28:46.9572384Z    [1m[94m= [0m[1mnote[0m: character appears once more
2026-12-12T22:28:46.9572619Z 
2026-12-12T22:28:46.9914646Z [1m[91merror[0m[1m: unknown start of token: \u{0}[0m
2026-12-12T22:28:46.9915617Z   [1m[94m--> [0msrc/cmd/hello.rs:45:1
2026-12-12T22:28:46.9916133Z    [1m[94m|[0m
2026-12-12T22:28:46.9916519Z [1m[94m45[0m [1m[94m|[0m ␀␀
2026-12-12T22:28:46.9916856Z    [1m[94m|[0m [1m[91m^^[0m
2026-12-12T22:28:46.9917156Z    [1m[94m|[0m
2026-12-12T22:28:46.9917914Z    [1m[94m= [0m[1mhelp[0m: source files must contain UTF-8 encoded text, unexpected null bytes might occur when a different encoding is used
2026-12-12T22:28:46.9918506Z    [1m[94m= [0m[1mnote[0m: character appears once more
2026-12-12T22:28:46.9918729Z 
2026-12-12T22:28:47.4039408Z [1m[91merror[E0382][0m[1m: borrow of moved value: `worker_id`[0m
2026-12-12T22:28:47.4040177Z    [1m[94m--> [0msrc/definition/resolver.rs:120:48
2026-12-12T22:28:47.4040876Z     [1m[94m|[0m
2026-12-12T22:28:47.4041278Z [1m[94m 55[0m [1m[94m|[0m     let worker_id = stage
2026-12-12T22:28:47.4050370Z     [1m[94m|[0m         [1m[94m---------[0m [1m[94mmove occurs because `worker_id` has type `std::string::String`, which does not implement the `Copy` trait[0m
2026-12-12T22:28:47.4051276Z [1m[94m...[0m
2026-12-12T22:28:47.4051723Z [1m[94m113[0m [1m[94m|[0m         worker_id,
2026-12-12T22:28:47.4052663Z     [1m[94m|[0m         [1m[94m---------[0m [1m[94mvalue moved here[0m
2026-12-12T22:28:47.4053205Z [1m[94m...[0m
2026-12-12T22:28:47.4054088Z [1m[94m120[0m [1m[94m|[0m         skills: loader::list_skills(&def.root, &worker_id),
2026-12-12T22:28:47.4054962Z     [1m[94m|[0m                                                [1m[91m^^^^^^^^^^[0m [1m[91mvalue borrowed here after move[0m
2026-12-12T22:28:47.4055614Z     [1m[94m|[0m
2026-12-12T22:28:47.4056128Z     [1m[94m= [0m[1mnote[0m: borrow occurs due to deref coercion to `str`
2026-12-12T22:28:47.4056901Z [1m[96mhelp[0m: consider cloning the value if the performance cost is acceptable
2026-12-12T22:28:47.4057432Z     [1m[94m|[0m
2026-12-12T22:28:47.4058010Z [1m[94m113[0m [1m[94m| [0m        worker_id[92m: worker_id.clone()[0m,
2026-12-12T22:28:47.4058570Z     [1m[94m|[0m                  [92m+++++++++++++++++++[0m
2026-12-12T22:28:47.4058824Z 
2026-12-12T22:28:47.4192899Z [1mFor more information about this error, try `rustc --explain E0382`.[0m
2026-12-12T22:28:47.4229860Z [1m[91merror[0m: could not compile `stexo` (bin "stexo") due to 3 previous errors
2026-12-12T22:28:47.4233779Z [1m[33mwarning[0m: build failed, waiting for other jobs to finish...
2026-12-12T22:28:47.4714170Z ##[error]Process completed with exit code 101.
2026-12-12T22:28:47.4847137Z Post job cleanup.
2026-12-12T22:28:47.5504752Z [command]/usr/bin/git version
2026-12-12T22:28:47.5557843Z git version 2.56.1
2026-12-12T22:28:47.5590235Z Temporarily overriding HOME='/home/runner/work/_temp/6ef57abe-4714-4102-94e9-0be594b207ae' before making global git config changes
2026-12-12T22:28:47.5591355Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:28:47.5592954Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:28:47.5622682Z Removing SSH command configuration
2026-12-12T22:28:47.5627247Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:28:47.5653753Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:28:47.5852170Z Removing HTTP extra header
2026-12-12T22:28:47.5856711Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:28:47.5892865Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:28:47.6124508Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:28:47.6125888Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:28:47.6148461Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:28:47.6158366Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:28:47.6158972Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:28:47.6159415Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:28:47.6160681Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:28:47.6184323Z /home/runner/work/_temp/git-credentials-b196e6f8-ed86-47d3-804b-3ab8c34e9d15.config
2026-12-12T22:28:47.6203390Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-b196e6f8\-ed86\-47d3\-804b\-3ab8c34e9d15\.config
2026-12-12T22:28:47.6231666Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:28:47.6265584Z /home/runner/work/_temp/git-credentials-b196e6f8-ed86-47d3-804b-3ab8c34e9d15.config
2026-12-12T22:28:47.6284143Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-b196e6f8\-ed86\-47d3\-804b\-3ab8c34e9d15\.config
2026-12-12T22:28:47.6316329Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:28:47.6330114Z /github/runner_temp/git-credentials-b196e6f8-ed86-47d3-804b-3ab8c34e9d15.config
2026-12-12T22:28:47.6346641Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-b196e6f8\-ed86\-47d3\-804b\-3ab8c34e9d15\.config
2026-12-12T22:28:47.6377399Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:28:47.6390870Z /github/runner_temp/git-credentials-b196e6f8-ed86-47d3-804b-3ab8c34e9d15.config
2026-12-12T22:28:47.6397543Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-b196e6f8\-ed86\-47d3\-804b\-3ab8c34e9d15\.config
2026-12-12T22:28:47.6422228Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:28:47.6612353Z Removing credentials config '/home/runner/work/_temp/git-credentials-b196e6f8-ed86-47d3-804b-3ab8c34e9d15.config'
2026-12-12T22:28:47.6732963Z Cleaning up orphan processes
```

## job clippy — failure
```
2026-12-12T22:28:29.6055629Z [1m[92m    Updating[0m crates.io index
2026-12-12T22:28:29.7722812Z [1m[92m     Locking[0m 68 packages to highest compatible versions
2026-12-12T22:28:29.7837569Z [1m[92m Downloading[0m crates ...
2026-12-12T22:28:29.8121755Z [1m[92m  Downloaded[0m clap_lex v1.1.2
2026-12-12T22:28:29.8344377Z [1m[92m  Downloaded[0m clap_complete v4.6.12
2026-12-12T22:28:29.8377791Z [1m[92m  Downloaded[0m anstream v1.0.1
2026-12-12T22:28:29.8396175Z [1m[92m  Downloaded[0m serde_json v1.0.157
2026-12-12T22:28:29.8473909Z [1m[92m  Downloaded[0m anstyle v1.0.15
2026-12-12T22:28:29.8488483Z [1m[92m  Downloaded[0m memchr v2.8.4
2026-12-12T22:28:29.8545833Z [1m[92m  Downloaded[0m equivalent v1.0.3
2026-12-12T22:28:29.8556426Z [1m[92m  Downloaded[0m unicode-ident v1.0.27
2026-12-12T22:28:29.8583566Z [1m[92m  Downloaded[0m heck v0.5.0
2026-12-12T22:28:29.8596027Z [1m[92m  Downloaded[0m colorchoice v1.0.6
2026-12-12T22:28:29.8605935Z [1m[92m  Downloaded[0m anstyle-query v1.1.6
2026-12-12T22:28:29.8617595Z [1m[92m  Downloaded[0m anstyle-parse v1.0.1
2026-12-12T22:28:29.8633521Z [1m[92m  Downloaded[0m clap_derive v4.6.9
2026-12-12T22:28:29.8654567Z [1m[92m  Downloaded[0m quote v1.0.47
2026-12-12T22:28:29.8680700Z [1m[92m  Downloaded[0m ryu v1.0.23
2026-12-12T22:28:29.8712097Z [1m[92m  Downloaded[0m autocfg v1.5.1
2026-12-12T22:28:29.8729988Z [1m[92m  Downloaded[0m clap_builder v4.6.10
2026-12-12T22:28:29.8800241Z [1m[92m  Downloaded[0m indexmap v2.15.0
2026-12-12T22:28:29.8863476Z [1m[92m  Downloaded[0m num-traits v0.2.19
2026-12-12T22:28:29.8901215Z [1m[92m  Downloaded[0m proc-macro2 v1.0.107
2026-12-12T22:28:29.8935549Z [1m[92m  Downloaded[0m serde_derive v1.0.230
2026-12-12T22:28:29.8964142Z [1m[92m  Downloaded[0m itoa v1.0.19
2026-12-12T22:28:29.8977501Z [1m[92m  Downloaded[0m anyhow v1.0.105
2026-12-12T22:28:29.9015291Z [1m[92m  Downloaded[0m is_terminal_polyfill v1.70.2
2026-12-12T22:28:29.9023737Z [1m[92m  Downloaded[0m strsim v0.11.1
2026-12-12T22:28:29.9035139Z [1m[92m  Downloaded[0m hashbrown v0.17.2
2026-12-12T22:28:29.9086420Z [1m[92m  Downloaded[0m serde_yaml v0.9.34+deprecated
2026-12-12T22:28:29.9118391Z [1m[92m  Downloaded[0m zmij v1.0.23
2026-12-12T22:28:29.9134307Z [1m[92m  Downloaded[0m unsafe-libyaml v0.2.11
2026-12-12T22:28:29.9164215Z [1m[92m  Downloaded[0m utf8parse v0.2.2
2026-12-12T22:28:29.9173011Z [1m[92m  Downloaded[0m syn v3.0.10
2026-12-12T22:28:29.9274032Z [1m[92m  Downloaded[0m chrono v0.4.46
2026-12-12T22:28:29.9336522Z [1m[92m  Downloaded[0m clap v4.6.10
2026-12-12T22:28:29.9431104Z [1m[92m  Downloaded[0m iana-time-zone v0.1.65
2026-12-12T22:28:29.9457190Z [1m[92m  Downloaded[0m serde v1.0.230
2026-12-12T22:28:29.9490820Z [1m[92m  Downloaded[0m serde_core v1.0.230
2026-12-12T22:28:29.9893800Z [1m[92m   Compiling[0m proc-macro2 v1.0.107
2026-12-12T22:28:29.9896506Z [1m[92m   Compiling[0m quote v1.0.47
2026-12-12T22:28:29.9899428Z [1m[92m   Compiling[0m unicode-ident v1.0.27
2026-12-12T22:28:29.9902207Z [1m[92m   Compiling[0m autocfg v1.5.1
2026-12-12T22:28:30.2586521Z [1m[92m    Checking[0m utf8parse v0.2.2
2026-12-12T22:28:30.3038299Z [1m[92m   Compiling[0m serde_core v1.0.230
2026-12-12T22:28:30.4680047Z [1m[92m   Compiling[0m num-traits v0.2.19
2026-12-12T22:28:30.6228702Z [1m[92m    Checking[0m anstyle-parse v1.0.1
2026-12-12T22:28:30.6287922Z [1m[92m    Checking[0m anstyle-query v1.1.6
2026-12-12T22:28:30.6641768Z [1m[92m    Checking[0m colorchoice v1.0.6
2026-12-12T22:28:30.6828925Z [1m[92m    Checking[0m anstyle v1.0.15
2026-12-12T22:28:30.7004359Z [1m[92m    Checking[0m is_terminal_polyfill v1.70.2
2026-12-12T22:28:30.7918430Z [1m[92m    Checking[0m anstream v1.0.1
2026-12-12T22:28:31.0067537Z [1m[92m   Compiling[0m iana-time-zone v0.1.65
2026-12-12T22:28:31.1548452Z [1m[92m   Compiling[0m zmij v1.0.23
2026-12-12T22:28:31.3734649Z [1m[92m   Compiling[0m heck v0.5.0
2026-12-12T22:28:31.4274435Z [1m[92m    Checking[0m clap_lex v1.1.2
2026-12-12T22:28:31.5108253Z [1m[92m   Compiling[0m syn v3.0.10
2026-12-12T22:28:31.5162037Z [1m[92m   Compiling[0m serde v1.0.230
2026-12-12T22:28:31.5250018Z [1m[92m    Checking[0m strsim v0.11.1
2026-12-12T22:28:31.6218209Z [1m[92m    Checking[0m clap_builder v4.6.10
2026-12-12T22:28:31.6949875Z [1m[92m   Compiling[0m chrono v0.4.46
2026-12-12T22:28:32.8398029Z [1m[92m    Checking[0m itoa v1.0.19
2026-12-12T22:28:32.9478086Z [1m[92m    Checking[0m equivalent v1.0.3
2026-12-12T22:28:32.9837908Z [1m[92m   Compiling[0m serde_json v1.0.157
2026-12-12T22:28:33.0808009Z [1m[92m    Checking[0m hashbrown v0.17.2
2026-12-12T22:28:33.1183877Z [1m[92m   Compiling[0m anyhow v1.0.105
2026-12-12T22:28:33.1368377Z [1m[92m   Compiling[0m stexo v0.1.0 (/home/runner/work/stexo/stexo)
2026-12-12T22:28:33.5804891Z [1m[92m    Checking[0m indexmap v2.15.0
2026-12-12T22:28:33.6477968Z [1m[92m    Checking[0m memchr v2.8.4
2026-12-12T22:28:33.8978001Z [1m[92m    Checking[0m unsafe-libyaml v0.2.11
2026-12-12T22:28:34.0972690Z [1m[92m    Checking[0m ryu v1.0.23
2026-12-12T22:28:34.9802883Z [1m[92m   Compiling[0m clap_derive v4.6.9
2026-12-12T22:28:34.9803828Z [1m[92m   Compiling[0m serde_derive v1.0.230
2026-12-12T22:28:35.9252335Z [1m[92m    Checking[0m clap v4.6.10
2026-12-12T22:28:35.9452354Z [1m[92m    Checking[0m clap_complete v4.6.12
2026-12-12T22:28:36.7894916Z [1m[92m    Checking[0m serde_yaml v0.9.34+deprecated
2026-12-12T22:28:37.3414592Z [1m[91merror[0m[1m: unknown start of token: \u{0}[0m
2026-12-12T22:28:37.3415551Z   [1m[94m--> [0msrc/cmd/completion.rs:13:1
2026-12-12T22:28:37.3417178Z    [1m[94m|[0m
2026-12-12T22:28:37.3417764Z [1m[94m13[0m [1m[94m|[0m ␀␀
2026-12-12T22:28:37.3418273Z    [1m[94m|[0m [1m[91m^^[0m
2026-12-12T22:28:37.3418713Z    [1m[94m|[0m
2026-12-12T22:28:37.3419965Z    [1m[94m= [0m[1mhelp[0m: source files must contain UTF-8 encoded text, unexpected null bytes might occur when a different encoding is used
2026-12-12T22:28:37.3421240Z    [1m[94m= [0m[1mnote[0m: character appears once more
2026-12-12T22:28:37.3421965Z 
2026-12-12T22:28:37.3441479Z [1m[91merror[0m[1m: unknown start of token: \u{0}[0m
2026-12-12T22:28:37.3442070Z   [1m[94m--> [0msrc/cmd/hello.rs:45:1
2026-12-12T22:28:37.3442619Z    [1m[94m|[0m
2026-12-12T22:28:37.3443008Z [1m[94m45[0m [1m[94m|[0m ␀␀
2026-12-12T22:28:37.3443437Z    [1m[94m|[0m [1m[91m^^[0m
2026-12-12T22:28:37.3443848Z    [1m[94m|[0m
2026-12-12T22:28:37.3444749Z    [1m[94m= [0m[1mhelp[0m: source files must contain UTF-8 encoded text, unexpected null bytes might occur when a different encoding is used
2026-12-12T22:28:37.3445700Z    [1m[94m= [0m[1mnote[0m: character appears once more
2026-12-12T22:28:37.3446119Z 
2026-12-12T22:28:37.7532821Z [1m[91merror[E0382][0m[1m: borrow of moved value: `worker_id`[0m
2026-12-12T22:28:37.7534400Z    [1m[94m--> [0msrc/definition/resolver.rs:120:48
2026-12-12T22:28:37.7535291Z     [1m[94m|[0m
2026-12-12T22:28:37.7536025Z [1m[94m 55[0m [1m[94m|[0m     let worker_id = stage
2026-12-12T22:28:37.7545014Z     [1m[94m|[0m         [1m[94m---------[0m [1m[94mmove occurs because `worker_id` has type `std::string::String`, which does not implement the `Copy` trait[0m
2026-12-12T22:28:37.7546806Z [1m[94m...[0m
2026-12-12T22:28:37.7547612Z [1m[94m113[0m [1m[94m|[0m         worker_id,
2026-12-12T22:28:37.7548641Z     [1m[94m|[0m         [1m[94m---------[0m [1m[94mvalue moved here[0m
2026-12-12T22:28:37.7549801Z [1m[94m...[0m
2026-12-12T22:28:37.7550886Z [1m[94m120[0m [1m[94m|[0m         skills: loader::list_skills(&def.root, &worker_id),
2026-12-12T22:28:37.7552244Z     [1m[94m|[0m                                                [1m[91m^^^^^^^^^^[0m [1m[91mvalue borrowed here after move[0m
2026-12-12T22:28:37.7553554Z     [1m[94m|[0m
2026-12-12T22:28:37.7554360Z     [1m[94m= [0m[1mnote[0m: borrow occurs due to deref coercion to `str`
2026-12-12T22:28:37.7555596Z [1m[96mhelp[0m: consider cloning the value if the performance cost is acceptable
2026-12-12T22:28:37.7556539Z     [1m[94m|[0m
2026-12-12T22:28:37.7557544Z [1m[94m113[0m [1m[94m| [0m        worker_id[92m: worker_id.clone()[0m,
2026-12-12T22:28:37.7558509Z     [1m[94m|[0m                  [92m+++++++++++++++++++[0m
2026-12-12T22:28:37.7559092Z 
2026-12-12T22:28:37.7677113Z [1mFor more information about this error, try `rustc --explain E0382`.[0m
2026-12-12T22:28:37.7754107Z [1m[91merror[0m: could not compile `stexo` (bin "stexo") due to 3 previous errors
2026-12-12T22:28:37.7772712Z [1m[33mwarning[0m: build failed, waiting for other jobs to finish...
2026-12-12T22:28:37.7785011Z [1m[91merror[0m: could not compile `stexo` (bin "stexo" test) due to 3 previous errors
2026-12-12T22:28:37.8016902Z ##[error]Process completed with exit code 101.
2026-12-12T22:28:37.8189187Z Post job cleanup.
2026-12-12T22:28:37.9028756Z [command]/usr/bin/git version
2026-12-12T22:28:37.9084494Z git version 2.56.1
2026-12-12T22:28:37.9122275Z Temporarily overriding HOME='/home/runner/work/_temp/e4c44a4e-f236-4ee1-a8e6-a8c850d88a7e' before making global git config changes
2026-12-12T22:28:37.9123596Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:28:37.9127966Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:28:37.9165388Z Removing SSH command configuration
2026-12-12T22:28:37.9171746Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:28:37.9212405Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:28:37.9578443Z Removing HTTP extra header
2026-12-12T22:28:37.9587938Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:28:37.9648455Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:28:37.9994077Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:28:38.0001468Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:28:38.0030202Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:28:38.0031102Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:28:38.0031881Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:28:38.0032563Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:28:38.0041427Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:28:38.0065049Z /home/runner/work/_temp/git-credentials-0f9dcc92-17a1-4dc7-b439-82543da5585d.config
2026-12-12T22:28:38.0077244Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-0f9dcc92\-17a1\-4dc7\-b439\-82543da5585d\.config
2026-12-12T22:28:38.0117152Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:28:38.0142543Z /home/runner/work/_temp/git-credentials-0f9dcc92-17a1-4dc7-b439-82543da5585d.config
2026-12-12T22:28:38.0157232Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-0f9dcc92\-17a1\-4dc7\-b439\-82543da5585d\.config
2026-12-12T22:28:38.0193504Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:28:38.0217234Z /github/runner_temp/git-credentials-0f9dcc92-17a1-4dc7-b439-82543da5585d.config
2026-12-12T22:28:38.0226869Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-0f9dcc92\-17a1\-4dc7\-b439\-82543da5585d\.config
2026-12-12T22:28:38.0260752Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:28:38.0285744Z /github/runner_temp/git-credentials-0f9dcc92-17a1-4dc7-b439-82543da5585d.config
2026-12-12T22:28:38.0293339Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-0f9dcc92\-17a1\-4dc7\-b439\-82543da5585d\.config
2026-12-12T22:28:38.0327289Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:28:38.0595974Z Removing credentials config '/home/runner/work/_temp/git-credentials-0f9dcc92-17a1-4dc7-b439-82543da5585d.config'
2026-12-12T22:28:38.0761229Z Cleaning up orphan processes
```

## job lines — failure
```
2026-12-12T22:28:27.7909929Z LTS
2026-12-12T22:28:27.7910502Z ##[endgroup]
2026-12-12T22:28:27.7911408Z ##[group]Runner Image
2026-12-12T22:28:27.7912179Z Image: ubuntu-26.04
2026-12-12T22:28:27.7912746Z Version: 20261129.15.1
2026-12-12T22:28:27.7914189Z Included Software: https://github.com/actions/runner-images/blob/ubuntu26/20261129.15/images/ubuntu/Ubuntu2604-Readme.md
2026-12-12T22:28:27.7915835Z Image Release: https://github.com/actions/runner-images/releases/tag/ubuntu26%2F20261129.15
2026-12-12T22:28:27.7916824Z ##[endgroup]
2026-12-12T22:28:27.7918310Z ##[group]GITHUB_TOKEN Permissions
2026-12-12T22:28:27.7920707Z Actions: read
2026-12-12T22:28:27.7921749Z Contents: write
2026-12-12T22:28:27.7922363Z Metadata: read
2026-12-12T22:28:27.7922970Z PullRequests: write
2026-12-12T22:28:27.7923977Z ##[endgroup]
2026-12-12T22:28:27.7927383Z Secret source: Actions
2026-12-12T22:28:27.7928590Z Cache mode: write
2026-12-12T22:28:27.7929657Z Prepare workflow directory
2026-12-12T22:28:27.8412928Z Prepare all required actions
2026-12-12T22:28:27.8484672Z Getting action download info
2026-12-12T22:28:28.1562194Z Download action repository 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1' (SHA:3d3c42e5aac5ba805825da76410c181273ba90b1)
2026-12-12T22:28:28.3298853Z Complete job name: lines
2026-12-12T22:28:28.4265763Z ##[group]Run actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1
2026-12-12T22:28:28.4266875Z with:
2026-12-12T22:28:28.4267326Z   repository: chussenot/stexo
2026-12-12T22:28:28.4271630Z   token: ***
2026-12-12T22:28:28.4272082Z   ssh-strict: true
2026-12-12T22:28:28.4272531Z   ssh-user: git
2026-12-12T22:28:28.4272989Z   persist-credentials: true
2026-12-12T22:28:28.4273475Z   clean: true
2026-12-12T22:28:28.4274026Z   sparse-checkout-cone-mode: true
2026-12-12T22:28:28.4274556Z   fetch-depth: 1
2026-12-12T22:28:28.4274994Z   fetch-tags: false
2026-12-12T22:28:28.4275444Z   show-progress: true
2026-12-12T22:28:28.4275890Z   lfs: false
2026-12-12T22:28:28.4276305Z   submodules: false
2026-12-12T22:28:28.4276899Z   set-safe-directory: true
2026-12-12T22:28:28.4277771Z   allow-unsafe-pr-checkout: false
2026-12-12T22:28:28.4278976Z env:
2026-12-12T22:28:28.4279430Z   CARGO_TERM_COLOR: always
2026-12-12T22:28:28.4279931Z ##[endgroup]
2026-12-12T22:28:28.6885816Z Syncing repository: chussenot/stexo
2026-12-12T22:28:28.6888342Z ##[group]Getting Git version info
2026-12-12T22:28:28.6889804Z Working directory is '/home/runner/work/stexo/stexo'
2026-12-12T22:28:28.6892149Z [command]/usr/bin/git version
2026-12-12T22:28:28.6904036Z git version 2.56.1
2026-12-12T22:28:28.6930219Z ##[endgroup]
2026-12-12T22:28:28.6942500Z Temporarily overriding HOME='/home/runner/work/_temp/e76fbea8-72b7-4a1b-9d92-a0e203066bab' before making global git config changes
2026-12-12T22:28:28.6945467Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:28:28.6947823Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:28:28.7015868Z Deleting the contents of '/home/runner/work/stexo/stexo'
2026-12-12T22:28:28.7019572Z ##[group]Determining repository object format
2026-12-12T22:28:28.7021955Z ##[endgroup]
2026-12-12T22:28:28.7023508Z ##[group]Initializing the repository
2026-12-12T22:28:28.7026247Z [command]/usr/bin/git init /home/runner/work/stexo/stexo
2026-12-12T22:28:28.7138665Z hint: Using 'master' as the name for the initial branch. This default branch name
2026-12-12T22:28:28.7140317Z hint: will change to "main" in Git 3.0. To configure the initial branch name
2026-12-12T22:28:28.7141872Z hint: to use in all of your new repositories, which will suppress this warning,
2026-12-12T22:28:28.7142859Z hint: call:
2026-12-12T22:28:28.7143352Z hint:
2026-12-12T22:28:28.7144150Z hint: 	git config --global init.defaultBranch <name>
2026-12-12T22:28:28.7144886Z hint:
2026-12-12T22:28:28.7145532Z hint: Names commonly chosen instead of 'master' are 'main', 'trunk' and
2026-12-12T22:28:28.7147201Z hint: 'development'. The just-created branch can be renamed via this command:
2026-12-12T22:28:28.7148664Z hint:
2026-12-12T22:28:28.7149459Z hint: 	git branch -m <name>
2026-12-12T22:28:28.7150441Z hint:
2026-12-12T22:28:28.7151978Z hint: Disable this message with "git config set advice.defaultBranchName false"
2026-12-12T22:28:28.7154101Z Initialized empty Git repository in /home/runner/work/stexo/stexo/.git/
2026-12-12T22:28:28.7164787Z [command]/usr/bin/git remote add origin https://github.com/chussenot/stexo
2026-12-12T22:28:28.7233441Z ##[endgroup]
2026-12-12T22:28:28.7235098Z ##[group]Disabling automatic garbage collection
2026-12-12T22:28:28.7236078Z [command]/usr/bin/git config --local gc.auto 0
2026-12-12T22:28:28.7285777Z ##[endgroup]
2026-12-12T22:28:28.7287428Z ##[group]Setting up auth
2026-12-12T22:28:28.7288495Z Removing SSH command configuration
2026-12-12T22:28:28.7290024Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:28:28.7314268Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:28:28.7820545Z Removing HTTP extra header
2026-12-12T22:28:28.7822920Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:28:28.7863115Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:28:28.8143115Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:28:28.8149878Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:28:28.8199743Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:28:28.8497437Z [command]/usr/bin/git config --file /home/runner/work/_temp/git-credentials-f1327d92-5482-47a4-8796-2b642906a946.config http.https://github.com/.extraheader AUTHORIZATION: basic ***
2026-12-12T22:28:28.8544036Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git.path /home/runner/work/_temp/git-credentials-f1327d92-5482-47a4-8796-2b642906a946.config
2026-12-12T22:28:28.8580809Z [command]/usr/bin/git config --local includeIf.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path /home/runner/work/_temp/git-credentials-f1327d92-5482-47a4-8796-2b642906a946.config
2026-12-12T22:28:28.8620264Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git.path /github/runner_temp/git-credentials-f1327d92-5482-47a4-8796-2b642906a946.config
2026-12-12T22:28:28.8655293Z [command]/usr/bin/git config --local includeIf.gitdir:/github/workspace/.git/worktrees/*.path /github/runner_temp/git-credentials-f1327d92-5482-47a4-8796-2b642906a946.config
2026-12-12T22:28:28.8686001Z ##[endgroup]
2026-12-12T22:28:28.8687658Z ##[group]Fetching the repository
2026-12-12T22:28:28.8694541Z [command]/usr/bin/git -c protocol.version=2 fetch --no-tags --prune --no-recurse-submodules --depth=1 origin +953b35cceb5f5c8d7ef429608f326a004588e705:refs/remotes/origin/ci/phase2-checks
2026-12-12T22:28:29.2133316Z From https://github.com/chussenot/stexo
2026-12-12T22:28:29.2134537Z  * [new ref]         953b35cceb5f5c8d7ef429608f326a004588e705 -> origin/ci/phase2-checks
2026-12-12T22:28:29.2143181Z [command]/usr/bin/git branch --list --remote origin/ci/phase2-checks
2026-12-12T22:28:29.2171801Z   origin/ci/phase2-checks
2026-12-12T22:28:29.2180097Z [command]/usr/bin/git rev-parse refs/remotes/origin/ci/phase2-checks
2026-12-12T22:28:29.2205092Z 953b35cceb5f5c8d7ef429608f326a004588e705
2026-12-12T22:28:29.2209921Z ##[endgroup]
2026-12-12T22:28:29.2211431Z ##[group]Determining the checkout info
2026-12-12T22:28:29.2212509Z ##[endgroup]
2026-12-12T22:28:29.2215383Z [command]/usr/bin/git sparse-checkout disable
2026-12-12T22:28:29.2269427Z [command]/usr/bin/git config --local --unset-all extensions.worktreeConfig
2026-12-12T22:28:29.2304234Z ##[group]Checking out the ref
2026-12-12T22:28:29.2308560Z [command]/usr/bin/git checkout --progress --force -B ci/phase2-checks refs/remotes/origin/ci/phase2-checks
2026-12-12T22:28:29.2410562Z Switched to a new branch 'ci/phase2-checks'
2026-12-12T22:28:29.2416666Z branch 'ci/phase2-checks' set up to track 'origin/ci/phase2-checks'.
2026-12-12T22:28:29.2423510Z ##[endgroup]
2026-12-12T22:28:29.2471569Z [command]/usr/bin/git log -1 --format=%H
2026-12-12T22:28:29.2498880Z 953b35cceb5f5c8d7ef429608f326a004588e705
2026-12-12T22:28:29.2731949Z ##[group]Run ./scripts/check-lines.sh github
2026-12-12T22:28:29.2732801Z [36;1m./scripts/check-lines.sh github[0m
2026-12-12T22:28:29.2769648Z shell: /usr/bin/bash -e {0}
2026-12-12T22:28:29.2770244Z env:
2026-12-12T22:28:29.2770690Z   CARGO_TERM_COLOR: always
2026-12-12T22:28:29.2771412Z ##[endgroup]
2026-12-12T22:28:29.2853356Z /home/runner/work/_temp/ac6faee3-5f8a-4882-85c8-1d5734853172.sh: line 1: ./scripts/check-lines.sh: Permission denied
2026-12-12T22:28:29.2869276Z ##[error]Process completed with exit code 126.
2026-12-12T22:28:29.3053232Z Post job cleanup.
2026-12-12T22:28:29.3900797Z [command]/usr/bin/git version
2026-12-12T22:28:29.3961544Z git version 2.56.1
2026-12-12T22:28:29.4007610Z Temporarily overriding HOME='/home/runner/work/_temp/2f53b840-7a31-473a-ad6d-4af5d9755167' before making global git config changes
2026-12-12T22:28:29.4009910Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:28:29.4012979Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:28:29.4055864Z Removing SSH command configuration
2026-12-12T22:28:29.4062787Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:28:29.4104299Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:28:29.4440276Z Removing HTTP extra header
2026-12-12T22:28:29.4447893Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:28:29.4493182Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:28:29.4842570Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:28:29.4844388Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:28:29.4860343Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:28:29.4862535Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:28:29.4864274Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:28:29.4865811Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:28:29.4873585Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:28:29.4902379Z /home/runner/work/_temp/git-credentials-f1327d92-5482-47a4-8796-2b642906a946.config
2026-12-12T22:28:29.4914055Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-f1327d92\-5482\-47a4\-8796\-2b642906a946\.config
2026-12-12T22:28:29.4952001Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:28:29.4977095Z /home/runner/work/_temp/git-credentials-f1327d92-5482-47a4-8796-2b642906a946.config
2026-12-12T22:28:29.4986379Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-f1327d92\-5482\-47a4\-8796\-2b642906a946\.config
2026-12-12T22:28:29.5019143Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:28:29.5042560Z /github/runner_temp/git-credentials-f1327d92-5482-47a4-8796-2b642906a946.config
2026-12-12T22:28:29.5051565Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-f1327d92\-5482\-47a4\-8796\-2b642906a946\.config
2026-12-12T22:28:29.5085724Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:28:29.5108585Z /github/runner_temp/git-credentials-f1327d92-5482-47a4-8796-2b642906a946.config
2026-12-12T22:28:29.5120035Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-f1327d92\-5482\-47a4\-8796\-2b642906a946\.config
2026-12-12T22:28:29.5158352Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:28:29.5425876Z Removing credentials config '/home/runner/work/_temp/git-credentials-f1327d92-5482-47a4-8796-2b642906a946.config'
2026-12-12T22:28:29.5657945Z Cleaning up orphan processes
```

## job fmt — failure
```
2026-12-12T22:28:32.0888709Z      let s = String::from_utf8(out.stdout).unwrap();
2026-12-12T22:28:32.0889397Z -    assert!(s.contains("no agent launched"), "plan says what it does: {s}");
2026-12-12T22:28:32.0889650Z +    assert!(
2026-12-12T22:28:32.0889823Z +        s.contains("no agent launched"),
2026-12-12T22:28:32.0890153Z +        "plan says what it does: {s}"
2026-12-12T22:28:32.0890314Z +    );
2026-12-12T22:28:32.0890498Z      assert!(s.contains("factory:    acme-engineering"), "{s}");
2026-12-12T22:28:32.0890752Z      assert!(s.contains("stage:      triage"), "{s}");
2026-12-12T22:28:32.0891028Z      assert!(s.contains("worker:     implement (role: implement)"), "{s}");
2026-12-12T22:28:32.0891310Z Diff in /home/runner/work/stexo/stexo/tests/resolve.rs:34:
2026-12-12T22:28:32.0891528Z  #[test]
2026-12-12T22:28:32.0891673Z  fn resolve_json_is_structured() {
2026-12-12T22:28:32.0891901Z      let out = stexo()
2026-12-12T22:28:32.0892258Z -        .args(["resolve", "--factory", FIXTURE, "--stage", "review", "--json"])
2026-12-12T22:28:32.0892505Z +        .args([
2026-12-12T22:28:32.0892643Z +            "resolve",
2026-12-12T22:28:32.0892798Z +            "--factory",
2026-12-12T22:28:32.0892963Z +            FIXTURE,
2026-12-12T22:28:32.0893107Z +            "--stage",
2026-12-12T22:28:32.0893249Z +            "review",
2026-12-12T22:28:32.0893397Z +            "--json",
2026-12-12T22:28:32.0893530Z +        ])
2026-12-12T22:28:32.0893656Z          .output()
2026-12-12T22:28:32.0893792Z          .unwrap();
2026-12-12T22:28:32.0893945Z      assert!(out.status.success());
2026-12-12T22:28:32.0894142Z Diff in /home/runner/work/stexo/stexo/tests/resolve.rs:49:
2026-12-12T22:28:32.0894356Z      assert_eq!(v["runner"], "linux-standard");
2026-12-12T22:28:32.0894589Z      assert_eq!(v["repositories"][0], "acme-eng/storefront");
2026-12-12T22:28:32.0894843Z      let instructions = v["instructions"].as_array().unwrap();
2026-12-12T22:28:32.0895405Z -    assert!(instructions.iter().any(|i| i["source"] == "blueprint stage prompt (inline)"));
2026-12-12T22:28:32.0895697Z +    assert!(instructions
2026-12-12T22:28:32.0895861Z +        .iter()
2026-12-12T22:28:32.0896040Z +        .any(|i| i["source"] == "blueprint stage prompt (inline)"));
2026-12-12T22:28:32.0896273Z      let skills = v["skills"].as_array().unwrap();
2026-12-12T22:28:32.0896516Z      assert!(skills.iter().any(|s| s == "repo-hygiene"));
2026-12-12T22:28:32.0896747Z      assert!(skills.iter().any(|s| s == "pr-flow"));
2026-12-12T22:28:32.0896996Z Diff in /home/runner/work/stexo/stexo/tests/resolve.rs:57:
2026-12-12T22:28:32.0897213Z  
2026-12-12T22:28:32.0897332Z  #[test]
2026-12-12T22:28:32.0897493Z  fn resolve_unknown_stage_fails_with_reason() {
2026-12-12T22:28:32.0897771Z -    let out = stexo().args(["resolve", "--factory", FIXTURE, "--stage", "nope"]).output().unwrap();
2026-12-12T22:28:32.0898035Z +    let out = stexo()
2026-12-12T22:28:32.0898216Z +        .args(["resolve", "--factory", FIXTURE, "--stage", "nope"])
2026-12-12T22:28:32.0898417Z +        .output()
2026-12-12T22:28:32.0898554Z +        .unwrap();
2026-12-12T22:28:32.0898733Z      assert_eq!(out.status.code(), Some(1));
2026-12-12T22:28:32.0899005Z      assert!(String::from_utf8_lossy(&out.stderr).contains("no stage"));
2026-12-12T22:28:32.0899242Z  }
2026-12-12T22:28:32.0902022Z Diff in /home/runner/work/stexo/stexo/tests/run.rs:45:
2026-12-12T22:28:32.0902293Z          .arg("--dry-run")
2026-12-12T22:28:32.0902428Z          .output()
2026-12-12T22:28:32.0902554Z          .unwrap();
2026-12-12T22:28:32.0902750Z -    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
2026-12-12T22:28:32.0902983Z +    assert!(
2026-12-12T22:28:32.0903105Z +        out.status.success(),
2026-12-12T22:28:32.0903248Z +        "stderr: {}",
2026-12-12T22:28:32.0903391Z +        String::from_utf8_lossy(&out.stderr)
2026-12-12T22:28:32.0903547Z +    );
2026-12-12T22:28:32.0903692Z      let s = String::from_utf8(out.stdout).unwrap();
2026-12-12T22:28:32.0903886Z      assert!(s.contains("status:     dry-run"), "{s}");
2026-12-12T22:28:32.0904258Z      assert!(s.contains("--append-system-prompt-file"), "{s}");
2026-12-12T22:28:32.0904480Z Diff in /home/runner/work/stexo/stexo/tests/run.rs:68:
2026-12-12T22:28:32.0904672Z      assert_eq!(plan["workerId"], "implement");
2026-12-12T22:28:32.0904937Z  
2026-12-12T22:28:32.0905121Z      let instructions = fs::read_to_string(run_dir.join("instructions.md")).unwrap();
2026-12-12T22:28:32.0905618Z -    assert!(instructions.contains("You are the Implementation worker"), "{instructions}");
2026-12-12T22:28:32.0905966Z -    assert!(instructions.contains("Review the diff and run the test suite."), "{instructions}");
2026-12-12T22:28:32.0906326Z +    assert!(
2026-12-12T22:28:32.0906493Z +        instructions.contains("You are the Implementation worker"),
2026-12-12T22:28:32.0906700Z +        "{instructions}"
2026-12-12T22:28:32.0906837Z +    );
2026-12-12T22:28:32.0906947Z +    assert!(
2026-12-12T22:28:32.0907124Z +        instructions.contains("Review the diff and run the test suite."),
2026-12-12T22:28:32.0907345Z +        "{instructions}"
2026-12-12T22:28:32.0907475Z +    );
2026-12-12T22:28:32.0907638Z      assert!(run_dir.join("skills/repo-hygiene/SKILL.md").is_file());
2026-12-12T22:28:32.0907879Z      assert!(run_dir.join("skills/pr-flow/SKILL.md").is_file());
2026-12-12T22:28:32.0908098Z      assert!(!run_dir.join("transcript.md").exists());
2026-12-12T22:28:32.0908303Z Diff in /home/runner/work/stexo/stexo/tests/run.rs:103:
2026-12-12T22:28:32.0908481Z          .arg("--json")
2026-12-12T22:28:32.0908613Z          .output()
2026-12-12T22:28:32.0908741Z          .unwrap();
2026-12-12T22:28:32.0908939Z -    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
2026-12-12T22:28:32.0909166Z +    assert!(
2026-12-12T22:28:32.0909293Z +        out.status.success(),
2026-12-12T22:28:32.0909434Z +        "stderr: {}",
2026-12-12T22:28:32.0909592Z +        String::from_utf8_lossy(&out.stderr)
2026-12-12T22:28:32.0909748Z +    );
2026-12-12T22:28:32.0909956Z      let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
2026-12-12T22:28:32.0910181Z      assert_eq!(v["status"], "dry-run");
2026-12-12T22:28:32.0910350Z      assert_eq!(v["stageId"], "review");
2026-12-12T22:28:32.0910539Z Diff in /home/runner/work/stexo/stexo/tests/run.rs:138:
2026-12-12T22:28:32.0910743Z          .env("STEXO_HARNESS_BIN", &fake)
2026-12-12T22:28:32.0910897Z          .output()
2026-12-12T22:28:32.0911021Z          .unwrap();
2026-12-12T22:28:32.0911220Z -    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
2026-12-12T22:28:32.0911454Z +    assert!(
2026-12-12T22:28:32.0911587Z +        out.status.success(),
2026-12-12T22:28:32.0911732Z +        "stderr: {}",
2026-12-12T22:28:32.0911875Z +        String::from_utf8_lossy(&out.stderr)
2026-12-12T22:28:32.0912032Z +    );
2026-12-12T22:28:32.0912172Z      let s = String::from_utf8(out.stdout).unwrap();
2026-12-12T22:28:32.0912368Z      assert!(s.contains("status:     success"), "{s}");
2026-12-12T22:28:32.0912537Z  
2026-12-12T22:28:32.0912681Z Diff in /home/runner/work/stexo/stexo/tests/run.rs:148:
2026-12-12T22:28:32.0912887Z      let run_dir = ws.join("runs").join(&run_id);
2026-12-12T22:28:32.0913139Z      let transcript = fs::read_to_string(run_dir.join("transcript.md")).unwrap();
2026-12-12T22:28:32.0913437Z      assert!(transcript.contains("fake transcript for:"), "{transcript}");
2026-12-12T22:28:32.0913733Z -    assert!(transcript.contains("--append-system-prompt-file"), "{transcript}");
2026-12-12T22:28:32.0913959Z +    assert!(
2026-12-12T22:28:32.0914125Z +        transcript.contains("--append-system-prompt-file"),
2026-12-12T22:28:32.0914318Z +        "{transcript}"
2026-12-12T22:28:32.0914444Z +    );
2026-12-12T22:28:32.0914548Z  
2026-12-12T22:28:32.0914670Z      let _ = fs::remove_dir_all(&ws);
2026-12-12T22:28:32.0914817Z  }
2026-12-12T22:28:32.1016124Z ##[error]Process completed with exit code 1.
2026-12-12T22:28:32.1141076Z Post job cleanup.
2026-12-12T22:28:32.1834257Z [command]/usr/bin/git version
2026-12-12T22:28:32.1876030Z git version 2.56.1
2026-12-12T22:28:32.1904288Z Temporarily overriding HOME='/home/runner/work/_temp/8223eae0-ffce-476a-8645-f267987e2cc2' before making global git config changes
2026-12-12T22:28:32.1905392Z Adding repository directory to the temporary git global config as a safe directory
2026-12-12T22:28:32.1909215Z [command]/usr/bin/git config --global --add safe.directory /home/runner/work/stexo/stexo
2026-12-12T22:28:32.1950007Z Removing SSH command configuration
2026-12-12T22:28:32.1957171Z [command]/usr/bin/git config --local --name-only --get-regexp core\.sshCommand
2026-12-12T22:28:32.1999326Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'core\.sshCommand' && git config --local --unset-all 'core.sshCommand' || :"
2026-12-12T22:28:32.2354346Z Removing HTTP extra header
2026-12-12T22:28:32.2366599Z [command]/usr/bin/git config --local --name-only --get-regexp http\.https\:\/\/github\.com\/\.extraheader
2026-12-12T22:28:32.2415053Z [command]/usr/bin/git submodule foreach --recursive sh -c "git config --local --name-only --get-regexp 'http\.https\:\/\/github\.com\/\.extraheader' && git config --local --unset-all 'http.https://github.com/.extraheader' || :"
2026-12-12T22:28:32.2673601Z Removing includeIf entries pointing to credentials config files
2026-12-12T22:28:32.2679969Z [command]/usr/bin/git config --local --name-only --get-regexp ^includeIf\.gitdir:
2026-12-12T22:28:32.2709642Z includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:28:32.2710065Z includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:28:32.2710411Z includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:28:32.2710644Z includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:28:32.2718511Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git.path
2026-12-12T22:28:32.2746440Z /home/runner/work/_temp/git-credentials-2a02b07a-ab7c-40e4-87f6-d3c7f70248ad.config
2026-12-12T22:28:32.2756688Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git.path \/home\/runner\/work\/_temp\/git\-credentials\-2a02b07a\-ab7c\-40e4\-87f6\-d3c7f70248ad\.config
2026-12-12T22:28:32.2796472Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path
2026-12-12T22:28:32.2825386Z /home/runner/work/_temp/git-credentials-2a02b07a-ab7c-40e4-87f6-d3c7f70248ad.config
2026-12-12T22:28:32.2833694Z [command]/usr/bin/git config --local --unset includeif.gitdir:/home/runner/work/stexo/stexo/.git/worktrees/*.path \/home\/runner\/work\/_temp\/git\-credentials\-2a02b07a\-ab7c\-40e4\-87f6\-d3c7f70248ad\.config
2026-12-12T22:28:32.2933397Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git.path
2026-12-12T22:28:32.2962661Z /github/runner_temp/git-credentials-2a02b07a-ab7c-40e4-87f6-d3c7f70248ad.config
2026-12-12T22:28:32.2970087Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git.path \/github\/runner_temp\/git\-credentials\-2a02b07a\-ab7c\-40e4\-87f6\-d3c7f70248ad\.config
2026-12-12T22:28:32.3030022Z [command]/usr/bin/git config --local --get-all includeif.gitdir:/github/workspace/.git/worktrees/*.path
2026-12-12T22:28:32.3058596Z /github/runner_temp/git-credentials-2a02b07a-ab7c-40e4-87f6-d3c7f70248ad.config
2026-12-12T22:28:32.3066966Z [command]/usr/bin/git config --local --unset includeif.gitdir:/github/workspace/.git/worktrees/*.path \/github\/runner_temp\/git\-credentials\-2a02b07a\-ab7c\-40e4\-87f6\-d3c7f70248ad\.config
2026-12-12T22:28:32.3103737Z [command]/usr/bin/git submodule foreach --recursive git config --local --show-origin --name-only --get-regexp remote.origin.url
2026-12-12T22:28:32.3362752Z Removing credentials config '/home/runner/work/_temp/git-credentials-2a02b07a-ab7c-40e4-87f6-d3c7f70248ad.config'
2026-12-12T22:28:32.3508202Z Cleaning up orphan processes
```

## job commits — skipped
```
﻿<?xml version="1.0" encoding="utf-8"?><Error><Code>BlobNotFound</Code><Message>The specified blob does not exist.
RequestId:b656db1d-e01e-0065-5d88-8a49a5000000
Time:2026-12-12T22:28:58.7975686Z</Message></Error>```

## job notify — none
```
﻿<?xml version="1.0" encoding="utf-8"?><Error><Code>BlobNotFound</Code><Message>The specified blob does not exist.
RequestId:8f72b973-d01e-007e-5e88-8a7c37000000
Time:2026-12-12T22:28:59.2731726Z</Message></Error>```
