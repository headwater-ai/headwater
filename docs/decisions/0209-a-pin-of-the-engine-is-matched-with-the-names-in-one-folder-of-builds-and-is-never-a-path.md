---
id: HW-DR-0209
status: current
status_since: 2027-01-01
summary: "The agent plugin takes the build that a repository pins from `~/.local/share/headwater/engines`. It compares the pin with the names there, by version and by label, so the text of a declaration never becomes a path. The `PATH` comes after the folder."
last_verified: 2027-01-01
title: "A pin of the engine is matched with the names in one folder of builds and is never a path"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
relations:
  traces_to:
    - HW-DR-0189
    - HW-DR-0195
---

# A pin of the engine is matched with the names in one folder of builds and is never a path

## Context

One agent plugin serves each repository of a person. Two repositories can pin two builds of the engine, one by the `engine` range and one by `engine_label`. The hooks and the MCP server of the plugin ran the one `headwater` on the `PATH`. So one of the two repositories got the wrong build ([#2986](https://github.com/headwater-ai/headwater/issues/2986)). An adopter could write `hw_engine` in `lib.local.sh` of the plugin. The MCP server had no such function, and a hand edit of `.mcp.json` stops each later write of the plugin.

The declaration of a repository can come from anybody. [HW-DR-0189](0189-the-consumer-declaration-states-where-the-engine-comes-from-and-a-hook-entry-reads-that-one-line-with-no-engine.md) rules that the plugin runs no file of the repository. A pin that selects the program to run is a new way from the text of a stranger to a program of the person. The label grammar of [HW-DR-0195](0195-a-build-label-is-a-name-of-its-own-and-a-corpus-asks-for-it-with-the-engine-label-key.md) does not close it, because `..` is a label in that grammar.

Two measurements set the form of the server. Claude Code 2.1.358 and the Copilot CLI 1.0.129 each replace `${name:-default}` in an argument of `.mcp.json` with the default before the program starts. Both start the server in the project, and the Copilot CLI sets no `CLAUDE_PROJECT_DIR`.

## Decision

**The builds of a person are in `~/.local/share/headwater/engines`.** No variable and no key moves the folder. `.headwater` is the directory of a corpus, so the folder does not take that name.

**A version and a label have a subfolder each.** `versions/<version>/headwater` is a build by version, and `labels/<label>/headwater` is a build by label. The text `0.22.0` is a version and also a label that a builder can choose. One level for the two would let a build with that label answer for the release.

**A pin is compared with the names in the folder and is never a path.** The shell lists the names, a program compares them, and the path that runs is made of a name that was listed. No check of the characters of a pin is then the only guard. A name that opens with a dot is not listed. For the selection, a label that holds `..` is refused before the comparison, also when a build has that name. The engine accepts such a label, and the plugin is narrower because the text is the one of a path that leaves a folder. The start of a session makes no path, so it compares such a label with the label of the engine and names it.

**A label decides alone.** A repository that states `engine_label` gets that build or the engine on the `PATH`, and never a build of `versions/`. With a range alone, the highest version that the range admits wins.

**The `PATH` comes after the folder.** A pin with no build in the folder runs the engine on the `PATH`, as each release before this one did. The start of a session then says in one line that this engine does not meet the pin. A pin in a form that the plugin does not read gives no such line, and the engine itself states that mismatch. A hook that ran nothing there would stop the checks of each person who has one good engine on the `PATH`.

**The selection is inline `sh` in the hook entries and in the MCP server, and one `awk` file of the plugin.** So the server starts as `sh -c`. The program of `awk` is not in the command. The `sh` of Git for Windows cuts a command at about 8,190 bytes, and a longer entry ends with a syntax error. A script file of `sh` does not load when git gives it the line ends of Windows. So each command reads `hooks/engine.awk` through `tr`, which removes those line ends. A new verb cannot do the work, because the engine that runs the verb is the one to choose. `awk` was a precondition of the hooks already. With no `awk`, no `tr` or no such file, the plugin selects no build.

**`hw_engine` of the plugin decides first.** The person wrote that file, and no text of the repository reaches it.

**What opens this again.** A person who cannot keep a folder under `HOME` opens the fixed path. A harness that starts a hook with no `sh` opens the form of the commands.

## Consequences

- One plugin with no edit serves repositories that pin different builds.
- A repository that pins nothing gets the engine and the lines that it got before. (Note of 2027-01-02: [#2987](https://github.com/headwater-ai/headwater/issues/2987) changed the line for two versions. It now ends with the command that updates the plugin. Where the plugin cannot read the declaration, for example with no `awk`, another line says so. The engine is the same.)
- On Windows, the MCP server now needs `sh` on the `PATH` of the agent tool.
- Each hook entry of the plugin is longer, because it lists the folder. `no_command_of_the_plugin_is_longer_than_the_shell_of_windows_reads` holds a limit of 7,500 bytes for each command.
- The plugin has one more file, and the manifest records its digest as it does for each other file.
- The range syntax has four evaluators. `engine/crates/resolve/tests/engine-ranges.tsv` is the table that holds the four.
- The committed entries of a repository do not read the folder. They keep their bytes, so no adopter gets a changed settings file.
- The skills and the agent of the plugin still call the engine that they find.
