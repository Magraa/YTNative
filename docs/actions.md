# GitHub Actions policy

`.github/workflows/ci.yml` is the only workflow. It checks the project and
publishes nothing. It has not run yet: the project is not on GitHub.

- Jobs run on pull requests to `main`, pushes to `main`, merge queues and manual
  runs. Standard GitHub-hosted runners are free for public repositories; a
  private one spends its owner's allowance, so there automatic jobs run only
  when the repository variable `YTNATIVE_AUTOMATIC_CI` is `true`.
  See [GitHub Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions).
- The `changes` job skips the Linux, macOS and Windows builds when only
  documentation changed. `docs-and-site` always runs the Python checks and
  `guardrails` the source and architecture policies. `release-gate` accepts
  skipped builds only when `changes` chose to skip them.
- Keep Actions pinned to reviewed commit SHAs and the default token read-only.
  Never run contributor code through `pull_request_target` with secrets, and use
  GitHub-hosted runners for it.
