# termos

A terminal workspace: persistent sessions, tabs and split panes, with a file finder and previews built in.
The command is `tos`. Source and docs: https://github.com/hugegene/termos

## Install

Put `tos` in a folder on your `PATH`, such as `~/.local/bin`. Or use the installer, which does the same,
checks the download, and adds `~/.local/bin` to your shell's `PATH` if it's missing (`TOS_NO_MODIFY_PATH=1`
skips that):

    curl -fsSL https://github.com/hugegene/termos/releases/latest/download/install.sh | sh

Then run `tos` to start or attach to the session "main". Later, `tos update` installs the newest release
(the status bar says when there's one).

## Optional tools

Some previews use other programs if they're installed. When one is missing, `tos` names the package:

- Neovim: `tos edit FILE`, and editing a pane's scrollback
- poppler: PDF previews
- ffmpeg: video previews
- rsvg-convert (librsvg), or an ffmpeg built with librsvg: SVG files as pictures
- gio or trash: deleting to the trash
- Python 3.9 or newer, the GitHub CLI and Claude Code: `tos chief`, which opens a Claude tab for each pull
  request that needs you

## License

MIT, see `LICENSE`. The licenses of the libraries built into `tos` are in `THIRD_PARTY_NOTICES.md`.
