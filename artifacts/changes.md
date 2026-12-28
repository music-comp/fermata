# Source changes through the imported baseline

Run `git show <commit>` from either worktree for the diff, file names and original claims. Dates are author dates. Counts come from the source tree changes, including documents. This chronology preserves dates and the actual implementation paths even when milestone documents disagree. Commit messages attest to work and do not confer acceptance.

| Date | Source commit | Subject | Paths changed | Fermata source examples |
|---|---|---|---:|---|
| 2026-01-30 | `116fc2c0c3c8edf27dd00c3f0263abaa89646874` | Initial commit | 2 |  |
| 2026-01-30 | `6ce3676962c32bf4f9b12423e62abc922e40cd72` | Initial commit. | 7 |  |
| 2026-01-30 | `198f24afc9b53c4e8e2022476c89aefac6c5b233` | Converted to cargo workspace. | 14 | Cargo.toml, src/lib.rs, src/main.rs |
| 2026-01-30 | `3a2df53a97a67f89d9490b6e4f75464d2af5759e` | Fix clippy warnings and failing doctest. | 2 | src/lib.rs |
| 2026-01-30 | `4d7f90df907bd48f469b70bfdcb338abfc96ea19` | Remove README include_str! that breaks crate publishing. | 1 | src/lib.rs |
| 2026-01-30 | `3d7f35727a879d67986b2d77bf425ceb16ce21d0` | Added initial desing doc. | 2 |  |
| 2026-01-31 | `5b463e7006b9d4e30680e66e59d639802c771d9e` | Put together a plan for reviewing MusicXML. | 9 |  |
| 2026-01-31 | `fe967ea8ca956883ef0c7ec42e363406ec2d30d0` | Added MusicXML triage/analysis doc. | 2 |  |
| 2026-01-31 | `ce0f98a9194c74e1c0a6f3bfea2fcf1f5c5bfe58` | Added analysis chunks. | 11 |  |
| 2026-01-31 | `133c79bb6c171167b81990e5dfab71d52478ffa9` | Added reviews. | 11 |  |
| 2026-01-31 | `30c7b6eb2c207c6e67fc393fe6679c07b21c994f` | Add IR assembly report with consistency analysis and type definitions. | 1 |  |
| 2026-01-31 | `23cd052d4ac7b9868a1734948f84ad6003465541` | Add Fermata IR types with comprehensive test coverage | 17 | src/ir/attributes.rs, src/ir/beam.rs, src/ir/common.rs |
| 2026-01-31 | `92d7b23caf1da15f68f6572d47f7fa9d01d98f0a` | Added bootstrapper for starting new dev sessions w/Claude. | 1 |  |
| 2026-01-31 | `1462693889ae96ac593245338d79ad59a48692b9` | Add MusicXML emitter foundation (Phase 2, Milestone 1) | 9 | Cargo.toml, src/ir/mod.rs, src/lib.rs |
| 2026-01-31 | `620d7027d7a9b124d6dceb0d05724f93f3829576` | Add MusicXML note, attributes, and barline emission (Phase 2, Milestones 2-3) | 2 | src/musicxml/emit.rs, src/musicxml/mod.rs |
| 2026-01-31 | `6ad82a1e96a3bd477c6107806bac3c348343020d` | Add MusicXML direction and notation emission (Phase 2, Milestone 4) | 1 | src/musicxml/emit.rs |
| 2026-01-31 | `9fc32bf1715ad33e87294742ba0be47b353c8efe` | Refactor emit.rs into focused submodules for better maintainability | 9 | src/musicxml/emit.rs, src/musicxml/emit/attributes.rs, src/musicxml/emit/barline.rs |
| 2026-01-31 | `b3a6c4f150199448d7b5192fda3a45f2af010748` | Added project 'logo' ... | 4 |  |
| 2026-01-31 | `a77028f150d54a1f70886325ecba830fb65da5ff` | Add MusicXML extended features emission (Phase 2, Milestone 5) | 4 | src/musicxml/emit/helpers.rs, src/musicxml/emit/notation.rs, src/musicxml/emit/note.rs |
| 2026-01-31 | `fd840613cc5a09660c01498e49771d4f4099527a` | Added phase 3 dev plans. | 7 |  |
| 2026-01-31 | `6cb481bb3c996122ed5d9c13141d0974843b4880` | Add comprehensive tests for MusicXML emit modules | 4 | src/musicxml/emit/attributes.rs, src/musicxml/emit/direction.rs, src/musicxml/emit/helpers.rs |
| 2026-01-31 | `0cdbc9362f71e3d33789fe8cc478b774600af901` | Add MusicXML parser foundation (Phase 3, Milestone 1) | 6 | Cargo.toml, src/musicxml/mod.rs, src/musicxml/parse.rs |
| 2026-01-31 | `50ab146a10f37026e1e9ae00e7ec9f05d51b48a8` | Implement MusicXML note and attributes parsing (Phase 3, Milestone 2) | 1 | src/musicxml/parse.rs |
| 2026-01-31 | `5f5303a3d10a89dde4b7ed2d0346c49b4786725c` | Add comprehensive tests for parsing and emit modules | 5 | src/musicxml/emit/note.rs, src/musicxml/emit/score.rs, src/musicxml/emit/voice.rs |
| 2026-01-31 | `21c8f0bd8a00c08d5a77422e4e01d0034762165a` | Implement barline and multi-voice parsing (Phase 3, Milestone 3) | 2 | src/musicxml/parse.rs, src/musicxml/reader.rs |
| 2026-01-31 | `d1476d1aafd0e6006324971f32f26b9afc3d3f6f` | Implement direction and notation parsing (Phase 3, Milestone 4) | 1 | src/musicxml/parse.rs |
| 2026-01-31 | `6cfda8e8914d362c7f1f725f75697f874bf51051` | Implement lyrics and score header parsing (Phase 3, Milestone 5) | 1 | src/musicxml/parse.rs |
| 2026-01-31 | `60d0be924644c23b342d26643d86ec799314c99b` | Updated doc. | 1 |  |
| 2026-02-01 | `65965edc1227bb895c7acbebefb489b8cb1eda0b` | Refactor parse.rs: split into module with separate tests file | 4 | src/musicxml/mod.rs, src/musicxml/parse.rs, src/musicxml/parse/mod.rs |
| 2026-02-01 | `8615f0793b965ab32c63d6810ad96e201e80da03` | Rename parse/emit modules to parser/emitter (nouns not verbs) | 23 | src/musicxml/emit.rs, src/musicxml/emit/attributes.rs, src/musicxml/emit/barline.rs |
| 2026-02-01 | `27f99069a560ac2bcd588cffef4be0a2379c4853` | Added phase 4 dev docs. | 6 |  |
| 2026-02-01 | `1ab2af86d18a73fefecb5969532a0b1ed5081750` | Implement Phase 4 Milestone 1: S-expr Read/Print Foundation | 12 | Cargo.toml, src/lib.rs, src/sexpr/ast.rs |
| 2026-02-01 | `70750f332a2ff5fb7fed5cce9264922e69fc784a` | Implement Phase 4 Milestone 2: Pitch, Duration, Beam, Note S-expr conversions | 5 | src/sexpr/convert/beam.rs, src/sexpr/convert/duration.rs, src/sexpr/convert/mod.rs |
| 2026-02-01 | `9e74f4e5fab6912e443d17f4e3288143b72b356d` | Implement Phase 4 Milestone 3: Attributes & Direction S-expr conversions | 4 | src/sexpr/convert/attributes.rs, src/sexpr/convert/common.rs, src/sexpr/convert/direction.rs |
| 2026-02-01 | `2c3cacb0604b3c2d0c02723ef13927fb4dcf06df` | Implement Phase 4 Milestone 4: Notation, Voice, Lyric S-expr conversions | 7 | src/sexpr/convert/lyric.rs, src/sexpr/convert/mod.rs, src/sexpr/convert/notation.rs |
| 2026-02-01 | `6b42a0d58546faf99024a6700f78834008d5e2be` | Added first milestone doc for Fermata syntax dev work. | 2 |  |
| 2026-02-01 | `65214a1cc62034157288454cfb56624bc91f09f5` | Added milestone 2. | 1 |  |
| 2026-02-01 | `785803e30b7aafca84a495493ae5b0a20cf71c83` | Added new phase 5 milestone docs. | 3 |  |
| 2026-02-01 | `5b73394d9535be2761572a3e1fd6c520eecda1d3` | Review and fix Phase 5 milestone docs against actual IR types | 5 |  |
| 2026-02-01 | `c4ee5a6f860ea2accb3e2d93833d7eee4b02e507` | Implement Phase 5 Milestone 1: Fermata language foundation | 17 | src/lang/ast.rs, src/lang/attributes.rs, src/lang/chord.rs |
| 2026-02-01 | `1a1fce6ab88b3b20051af306749a16d658544c4a` | Implement Phase 5 Milestone 2: Core musical elements | 5 | src/lang/ast.rs, src/lang/duration.rs, src/lang/error.rs |
| 2026-02-01 | `4f1e118ed2d289f70da86566ef3378c1175b8793` | Implement Phase 5 Milestone 3: Compound structures | 6 | src/lang/chord.rs, src/lang/connectors.rs, src/lang/grace.rs |
| 2026-02-01 | `9b9b1f2c0dc7ecb4888fbba1315066180b9edf96` | Implement Phase 5 Milestone 4: Attributes & Directions | 4 | src/lang/attributes.rs, src/lang/direction.rs |
| 2026-02-01 | `dcd1a6007b8fc55c2e9bd68e653d2b63858fe117` | Implement Phase 5 Milestone 5: Score Assembly & CLI | 6 | src/lang/compiler.rs, src/lang/measure.rs, src/lang/mod.rs |
| 2026-02-01 | `4a3a255bd4255c14776d914d72bccbe9f9be4e97` | Updated docs. | 3 |  |
| 2026-02-01 | `d3534b97e406ac31f7280bf76d41c5a2d6586ea1` | Formatting. | 29 | src/lang/attributes.rs, src/lang/chord.rs, src/lang/compiler.rs |
| 2026-02-01 | `7ff0245c71428ff9d17539681f9dc6e3a40617e9` | Fix clippy and formatting warnings | 9 | src/lang/ast.rs, src/lang/chord.rs, src/lang/direction.rs |
| 2026-02-01 | `d4d577d0a4f9fccd1accbbc37bd20a34292e6114` | Remove unused test imports | 2 | src/lang/measure.rs, src/lang/tuplet.rs |
| 2026-02-01 | `82d43781353f5e6e3572b49e0a1811dd20f9000b` | Improve test coverage for sexpr/convert and musicxml modules | 5 | src/musicxml/emitter/barline.rs, src/musicxml/parser/tests.rs, src/sexpr/convert/attributes.rs |
| 2026-02-01 | `b01feaceede23c175739948d3a66232544035e9d` | Add integration tests for sexpr/printer.rs | 1 | src/sexpr/printer.rs |
| 2026-02-01 | `b2b3530e894ba6e2f8aba1f76a0903c1c03c50b4` | Add self-closing element tests for musicxml/parser | 1 | src/musicxml/parser/tests.rs |
| 2026-02-01 | `fd65dc367f4196798fcb1060d23553b8b826a993` | Updated docs. | 5 |  |
| 2026-02-01 | `d5876675343bc9ab9e767d6f5887e849c0d0347f` | Formatting. | 1 | src/sexpr/printer.rs |
| 2026-02-01 | `648da225c7e5d58d390303b32c76e6d616ec6225` | Added CI/CD. | 3 |  |
| 2026-02-01 | `dcd7731a86c4d78b49de94f18fe3259f271f89a0` | Fix rustdoc warnings | 7 | src/ir/common.rs, src/lang/chord.rs, src/lang/duration.rs |
| 2026-02-01 | `aad013ef273555c8f7f1af4fc00e06f1865009c3` | Updated CI/CD. | 1 |  |
| 2026-02-01 | `bb02e61cd7bd6e644d3b778679f0f9ac53b99cfd` | Fixed badge and build link. | 1 |  |
| 2026-02-01 | `37b23179861c52644d5643852c4e83474b93e62d` | Upgrade nom from 7.1.3 to 8.0.0 | 3 | Cargo.toml, src/sexpr/parser.rs |
| 2026-02-01 | `5b2e0c8dace92d0f0f80d59fb3a804ffa9f63622` | Updated formatting. | 1 | src/sexpr/parser.rs |
| 2026-02-02 | `2a9c04024abe743c89d5bd47d0bdd16f3c3de4d0` | Updated/added docs. | 7 |  |
| 2026-02-02 | `aebb4bf1f52a3407b1ca5e239a3fba209cf16c0c` | Migrate CLI from stdlib to clap with show commands | 4 | Cargo.toml, src/main.rs, src/show.rs |
| 2026-02-02 | `4ce30b5afdff21eb7d19666f10b186a272f424b2` | Add import command for MusicXML to Fermata Lisp conversion | 3 | src/main.rs, src/sexpr/convert/mod.rs, src/sexpr/convert/score.rs |
| 2026-02-02 | `cab25d11a5508847095fdbc4dcbf21fdd51fab73` | Update README to reflect implemented vs planned features | 1 |  |
| 2026-02-02 | `756b1fdfd77fd860e994165a1b0f7c1ce7a21a60` | Centralize version in workspace Cargo.toml | 3 | Cargo.toml |
| 2026-02-02 | `c46d18fdf7668198a5e671d069653666f06b207f` | Bumped version for this dev cycle. | 2 |  |
| 2026-02-02 | `fae0b02755dd1c79af1ac9c98880bedac2543013` | Updated TODOs. | 1 |  |
| 2026-02-02 | `6a6704388413769b3d566837203212ffa8ac57aa` | Add comprehensive test coverage for sexpr/convert/score.rs | 1 | src/sexpr/convert/score.rs |
| 2026-02-02 | `1f0d429a1d7040544c30914ef2cd7e644fd76c0d` | Updated docs. | 1 |  |
| 2026-02-02 | `3724f48703040904b33e334db40861f368c2f999` | Add high-level library API with parse() and compile() | 3 | src/lang/error.rs, src/lib.rs |
| 2026-02-02 | `e89006dd7ddb9a67101ed1626af830f95f28d03b` | Updated TODO. | 1 |  |
| 2026-02-02 | `77699b348889f664dac0a7abdcd6cefecfca8822` | First phase 6 docs. | 3 |  |
| 2026-02-02 | `82d19733a24fd31e3f08a5d6e0a72fa61d4944c1` | Implement Phase 6a-M1: REPL loop with line editing | 11 | Cargo.toml, src/lib.rs, src/main.rs |
| 2026-02-02 | `7ce32aa1ddce5b79ee589f453189b3028763d21c` | Updated TODOs. | 1 |  |
| 2026-02-02 | `2942edc1c80d8e2b115c9be83c59d1576e61acc8` | Updated docs. | 4 |  |
| 2026-02-02 | `cb785a196c126acaa1a52894c9ad823084d528cf` | Add REPL session state with Lisp-style history variables | 3 | src/repl/commands.rs, src/repl/mod.rs, src/repl/session.rs |
| 2026-02-02 | `9e9308e9979ea7ef86e2125ba0bb3a48ffad2636` | Wire up display mode to REPL output formatting | 2 | src/repl/display.rs, src/repl/mod.rs |
| 2026-02-02 | `6f3ba1621d6c05c0623252deb22be1a1561f7227` | Add MEI and MIDI display modes for verovioxide integration | 3 | src/repl/commands.rs, src/repl/display.rs, src/repl/session.rs |
| 2026-02-02 | `7bfb8da1697b1907f5a8548f3e949d5b9ffcca4a` | Implement Phase 3: verovioxide rendering integration | 6 | Cargo.toml, src/repl/display.rs, src/repl/error.rs |
| 2026-02-02 | `41eac4f2550a95a11213cfd9fea40348e3340aad` | Improve PNG rendering resolution for terminal display | 2 | src/repl/render.rs |
| 2026-02-02 | `9756e7760cf6d1d003143557ab406960dc66d162` | Fix PNG rendering: configure before load, increase resolution | 1 | src/repl/render.rs |
| 2026-02-02 | `4e1d9d159d86a2e1901a89e1175a9ac738fed422` | Add default attributes to first measure for Verovio compatibility | 2 | src/lang/compiler.rs, src/lang/part.rs |
| 2026-02-02 | `65d760207020798731a655667febb741c94f178b` | Fix Quick Reference syntax in README | 1 |  |
| 2026-02-02 | `9e05003d9ce5a7383a550f7bfe8e0caf0d54e593` | Cache Verovio toolkit to speed up rendering | 1 | src/repl/render.rs |
| 2026-02-03 | `a534e4d82dba329c71894503ed049c83694d146f` | Add fast terminal rendering with dark mode support | 7 | Cargo.toml, src/main.rs, src/repl/commands.rs |
| 2026-02-03 | `05f8c503fcf2017007e11da36aa2e1be4852f166` | Add syntax highlighting with rainbow parentheses | 6 | Cargo.toml, src/repl/commands.rs, src/repl/highlighter.rs |
| 2026-02-03 | `6eab9601403b8e2c109e87e8ae54330c92359486` | Add configurable banner and colorized help text | 15 | Cargo.toml, assets/repl/banner.txt, src/lang/compiler.rs |
| 2026-02-06 | `33ac880578003d5e4d5a85857b744386160468e9` | Updated banner with colours. | 1 | assets/repl/banner.txt |
| 2026-02-06 | `a75ede6250ac5d77494199bc1803a90b98a05cbd` | More display tweaks. | 2 | src/repl/display.rs, src/repl/prompt.rs |
| 2026-02-06 | `313c842102fa96a5f000effe0356e0a771db6fc6` | Add dynamic prompt with line counter and colors | 3 | src/repl/display.rs, src/repl/mod.rs, src/repl/prompt.rs |
| 2026-02-06 | `74d2c657ea5d890019edcff8373329b04a494853` | Fix CI/CD and refactor Makefile push target | 4 | Cargo.toml |
| 2026-02-06 | `839956a0c917f0216287e9ad5ae7cbaeed53bf4e` | Changed order of pushes. | 1 |  |
| 2026-02-07 | `fe33a126ef54a0f4a19b4288596b0246a458dfcf` | Updated deps. | 1 | Cargo.toml |
| 2026-02-15 | `b79a944ba4b41225ce938808d269ea2929135f85` | Updated cargo lock. | 1 |  |
| 2026-02-15 | `427dcd929c32eb7936e4751baa952bb7129f0fa5` | Add design doc 0034 and revise 0032/0033 for actual architecture | 3 |  |
| 2026-02-15 | `18e6bc8481cc93ba813935b727eab0e7a170c32b` | Review and revise 0032 design doc per Rust best practices | 1 |  |
| 2026-02-16 | `c80f4564bce54e78e8f59f02bc0c1ddd8c2d7a6f` | Implement Phase 6a Milestone 2: Session Model & Manager | 6 | src/repl/commands.rs, src/repl/env.rs, src/repl/manager.rs |
| 2026-02-16 | `aab94c952e7b0b0715e8033367e79b75b78f6444` | Review and revise 0033 design doc per Rust best practices | 1 |  |
| 2026-02-16 | `e3691438c4f7ce6eb7723d8d1a821e924f24d58a` | Implement Phase 6a Milestone 3: Typed History & Query | 7 | src/repl/commands.rs, src/repl/display.rs, src/repl/history.rs |
