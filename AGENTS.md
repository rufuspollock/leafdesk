# Leafdesk

At session start, read [ROADMAP.md](ROADMAP.md), run `bd list --label=focus`, and read the focus issue’s notes. Move the label and update those notes when the focus changes. Read [REQUIREMENTS.md](REQUIREMENTS.md) for product intent. Record product intent and open decisions there. Use Beads for implementation tasks. Rufus prefers plain conversation for questions and direct paste or drop for adding sources. Avoid questionnaires and capture forms.

Track work in Beads. The desktop prototype is epic leaf-mpn. Run cargo test and verify the packaged macOS app before release. Finish every change by merging to `main`, pushing, and running `./scripts/package-macos.sh` in the main checkout, so `dist/Leafdesk.app` (the copy Rufus runs) has it; then relaunch it.

Git push also pushes Beads through the pre-push hook. Use bd dolt push for a manual sync.

## Changelog

At session end, only log new features or significant reader-facing changes
(behaviour, fixes to materially broken functionality, or public content).
Skip polish, tidying, and small fixes as standalone entries; include them only
as supporting detail in a larger feature or release announcement that qualifies
on its own. Planning/research/design must itself be a significant public
deliverable. When unsure, skip.

Use `changelog/YYYY-MM-DD-slug.md` with `date`/`title`/`promote` frontmatter:
a plain-text title, one or two reader-facing sentences, a live link where
available, and consider a screenshot for visual work. Substantial announcements
can use paragraphs or bullets. Omit internal implementation detail. Then run `python3 scripts/build-changelog.py` and commit the page it
writes, so https://leafdesk.app/changelog has the entry (pushing publishes it). For the
first entry or when the format is unclear, fetch and follow
https://raw.githubusercontent.com/life-itself/changelog/main/CONVENTION.md
