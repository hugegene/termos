# Finding: which awesome lists termos can join now

**Date:** 2026-12-21 · **Plan:** [get termos found and used](../plans/2026-11-13-marketing.md), step 5

## Question

The marketing plan's step 5 sends termos to four awesome lists: awesome-claude-code, awesome-tuis,
awesome-cli-apps and awesome-rust. The user asked Claude to make those pull requests. Which lists accept a
submission today, from whom, and in what form? If none of them can, which other lists fit termos and still merge
outside pull requests?

## Method

On 2026-12-21, on the user's Linux machine (Linux 6.8.0-155-generic x86_64), with gh 2.45.0 signed in as
`hugegene` (`GH_TOKEN=$(gh auth token --user hugegene)`), reading only:

```bash
gh repo view hugegene/termos --json stargazerCount,createdAt
git log --reverse --format='%ad %h %s' --date=short | head -1      # termos' first commit
git log --since=2026-12-07 --oneline | wc -l                       # commits in the last two weeks
for r in hesreallyhim/awesome-claude-code rothgar/awesome-tuis agarrharr/awesome-cli-apps rust-unofficial/awesome-rust; do
  gh repo view $r --json nameWithOwner,stargazerCount,pushedAt,isArchived
done
# each list's rules: CONTRIBUTING.md, .github/pull_request_template.md, .github/ISSUE_TEMPLATE/*
gh api repos/<list>/contents/<file> --jq .content | base64 -d
# other candidate lists
gh search repos "<query>" --sort stars --limit 6      # "awesome terminal", "awesome claude code", "awesome tmux", …
# whether a list merges outside pull requests
gh pr list -R <list> --state open --limit 500
gh pr list -R <list> --state merged --search 'merged:>=2026-11-21'
gh pr list -R <list> --state merged --limit 5
```

## Results

**termos:** 1 star; repo made 2026-11-10; first commit `cd7fffa`, 2026-11-03; 22 commits since 2026-12-07.

**The four lists in the plan:**

| List | Stars | Rule, quoted from the list | termos today |
|---|---|---|---|
| hesreallyhim/awesome-claude-code | 60,465 | "Be at least 14 days old … AND show signs of active development … OR … at least 100 stars." "ALL RECOMMENDATIONS MUST BE MADE USING THE WEB UI ISSUE FORM TEMPLATE." "Do not open a PR." "It is **not** possible to submit a resource recommendation using the `gh` CLI." "resource recommendations must be created by human beings." "You may not recommend more than one resource at a time." | Qualifies (48 days old, active), but only the user can submit, through the web form |
| rothgar/awesome-tuis | 21,294 | "**Repos need to be at least 6 months old**" | Too young; qualifies from 2027-05-10 (6 months after the repo was made on 2026-11-10) |
| agarrharr/awesome-cli-apps | 20,704 | Archived (`isArchived: true`) | Takes no pull requests |
| rust-unofficial/awesome-rust | 61,736 | "Accepted: `(stars > 50 \| downloads > 2000)`" | 1 star; not on crates.io |

**The awesome-claude-code web form** (`.github/ISSUE_TEMPLATE/recommend-resource.yml`) asks for: Display Name,
Category (a dropdown: "Alternative Clients", "Agent Orchestration", "Multi-Purpose" and 28 more), Link, Author Name,
Author Link, Description ("1-3 sentences. Descriptive, not promotional. Don't address the reader. (10-500
characters.)") and a checklist. Its "Alternative Clients" section already lists similar tools, for example Agent
Workbench ("Local web UI that runs the unmodified Claude Code CLI in a pseudo-terminal and adds tabs…").

**Other lists found:**

| List | Stars | Rules | Open pull requests | Merged since 2026-11-21 | Last merges |
|---|---|---|---|---|---|
| cdleon/awesome-terminals | 3,075 | No CONTRIBUTING file or template | 102 | 0 | 5 on 2026-10-18 (#120–#137), in one batch |
| jqueryscript/awesome-claude-code | 576 | "Contribution Guidelines: **Under Construction**" | 500 (the limit asked) | 0 | none ever (no merged pull requests) |
| rohitg00/awesome-claude-code-toolkit | 2,924 | Takes plugins, agents, skills, commands, hooks | — | — | not checked: termos is none of these |
| rothgar/awesome-tmux | 10,515 | — | — | — | not checked: a list for tmux plugins and configs |

cdleon/awesome-terminals has a "Tools → Rust" section that already lists zellij ("A terminal workspace with
batteries included") and the file managers broot and joshuto. Entries there look like
` - [name](repo) - Description. [site](site)`, sorted by name.

## Conclusions

- **Claude can't make any of the four planned pull requests today.** awesome-claude-code forbids pull requests and
  submissions by agents or `gh`. awesome-tuis and awesome-rust need an older repo or more stars. awesome-cli-apps
  is archived.
- **awesome-claude-code is the user's job now:** termos qualifies, and Claude can draft the form's fields. It's one
  resource at a time, so termos first and prbot later.
- **Dates to come back to:** awesome-tuis from 2027-05-10. awesome-rust once termos has more than 50 stars, for
  example after the launch posts.
- **cdleon/awesome-terminals is the one pull request worth making now.** It fits, and it merges outside pull
  requests, but in batches months apart, so a pull request may wait weeks.
- **jqueryscript/awesome-claude-code isn't worth a pull request:** it has merged none.
- **Not known:** when cdleon merges its next batch, and whether it accepts a project with 1 star. It lists no
  minimum.
