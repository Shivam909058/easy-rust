#!/usr/bin/env bash
# One-time setup after the repository is pushed to GitHub.
#
#   1. Replaces the OWNER placeholder (docs, CODEOWNERS, book config) with your account.
#   2. Turns on GitHub Pages (built by .github/workflows/docs.yml).
#   3. Protects `main`: changes land only through pull requests, CI must pass, and
#      only the code owner (you, via .github/CODEOWNERS) can approve them.
#
# Usage:  scripts/setup-github.sh <github-user-or-org> [repo-name]
# Needs:  gh, logged in with admin rights on the repo (gh auth login).
set -euo pipefail

owner="${1:?usage: scripts/setup-github.sh <github-user-or-org> [repo-name]}"
repo="${2:-easy-rust}"
cd "$(dirname "$0")/.."

echo "1/3 Filling in $owner/$repo"
{ grep -rIl --exclude-dir=target --exclude-dir=.git --exclude-dir=.rt --exclude=setup-github.sh \
  -e 'OWNER' . || true; } | while read -r f; do
  sed -i.bak -e "s#OWNER/easy-rust#$owner/$repo#g" -e "s#@OWNER#@$owner#g" \
    -e "s#OWNER\.github\.io/easy-rust#$owner.github.io/$repo#g" -e "s#/easy-rust/book/#/$repo/book/#g" "$f"
  rm -f "$f.bak"
  echo "   updated $f"
done
echo "   commit and push these changes."

echo "2/3 Enabling GitHub Pages (source: GitHub Actions)"
gh api -X POST "repos/$owner/$repo/pages" -f build_type=workflow >/dev/null 2>&1 \
  || gh api -X PUT "repos/$owner/$repo/pages" -f build_type=workflow >/dev/null

echo "3/3 Protecting main"
gh api -X PUT "repos/$owner/$repo/branches/main/protection" --input - >/dev/null <<JSON
{
  "required_status_checks": {
    "strict": true,
    "contexts": ["Test (ubuntu-latest)", "Test (macos-latest)"]
  },
  "enforce_admins": false,
  "required_pull_request_reviews": {
    "require_code_owner_reviews": true,
    "required_approving_review_count": 1,
    "dismiss_stale_reviews": true
  },
  "restrictions": null,
  "required_conversation_resolution": true,
  "allow_force_pushes": false,
  "allow_deletions": false
}
JSON
echo "Done. Pull requests to main now need CI to pass and an approval from @$owner."
