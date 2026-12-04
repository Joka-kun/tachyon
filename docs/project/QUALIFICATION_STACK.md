# Temporary qualification stack

Purpose: validate the combined AdGuard/Smart Detect and Telegram Observer/AI Doctor snapshot changes without merging either PR.

- Qualification branch: `qualification/product-upstream-integration-telegram-ai-doctor-stack-20261204`
- Merge commit: `94c94edb85cf7c2d2183609f930c6aee283769e7`
- Parent PR #91 head: `a94878361b84fc7bdbdaf034598db48d64acafb6`
- Parent PR #96 head: `152bf7fe77f32b03e183742ec966da9914937da5`
- Common base: PR #90 head `b0d79e07132e3f937ca3cffb9f388db954648e53`
- PR #91 changed files: `src/adguard_hosts.rs`, `src/smart_detect.rs`
- PR #96 changed files: `src/ai_doctor.rs`, `src/tg_bot.rs`, `src/tg_bot/tests.rs`
- File-path overlap between #91 and #96: none.

This is a CI-only integration branch. It does not merge PRs, change the product branch, promote packages, install software, modify a router, or deploy anything. Do not merge this branch directly; use the CI result to guide parent-first PR reconciliation.
