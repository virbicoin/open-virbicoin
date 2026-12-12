#!/usr/bin/env bash
#
# release.sh — Semi-automated helper for the open-virbicoin (ovbc) release cycle.
#
# Branch model (go-virbicoin / go-ethereum style):
#   - main          : Mainline development. Always vX.Y.Z, built as "unstable".
#   - dev           : Feature integration and verification.
#   - release/X.Y   : Maintenance line. Stable release tags live here.
#
# Release cycle:
#   1. Development : main is vX.Y.Z and is built without `--features final`, so
#                    the client reports "Ovbc/vX.Y.Z-unstable/...".
#   2. Release     : finalize the vX.Y.Z entry in CHANGELOG.md on main, then
#                    merge main into release/X.Y, tag vX.Y.Z and push. The
#                    release workflow builds the plain tag with `--features
#                    final`, so the published binaries report
#                    "Ovbc/vX.Y.Z-stable/...".
#   3. Post-release: bump main's patch number for the next development cycle
#                    (main stays "unstable").
#
# Unlike go-virbicoin (which runs GoReleaser locally), the open-virbicoin release
# binaries are produced by the GitHub Actions workflow
# (.github/workflows/release.yml) when the vX.Y.Z tag is pushed. This script only
# drives the git/branch/tag flow and then leaves the draft release for you to
# review and publish.
#
# Usage:
#   build/release.sh            Release main's version as a stable build on
#                               release/X.Y, then advance main to the next patch.
#   build/release.sh --dry-run  Print the steps without making any changes,
#                               pushes, or releases.
#
# Requirements:
#   - Clean working tree (no uncommitted changes)
#   - Run from the main branch, and main must be exactly origin/main
#   - The release tag must not exist yet, locally or on origin: a release never
#     moves a tag
#   - The version is the same in Cargo.toml and crates/util/version/Cargo.toml,
#     and Cargo.lock has it on exactly two lines (the two crates)
#   - CHANGELOG.md has a heading for vX.Y.Z that is not marked "unreleased"
#   - A GPG key that git can sign with: the commits are signed (-S) and the
#     tag is a signed, annotated tag (-s)
#   - GITHUB_TOKEN (or GH_TOKEN) must be set (~/.gvbc_token.env is sourced)
#
set -euo pipefail

cd "$(git rev-parse --show-toplevel)"

ROOT_MANIFEST="Cargo.toml"
VERSION_MANIFEST="crates/util/version/Cargo.toml"
REPO="virbicoin/open-virbicoin"
DRY_RUN=0
case "$#:${1:-}" in
  0:) ;;
  1:--dry-run) DRY_RUN=1 ;;
  *) printf 'Usage: %s [--dry-run]\n' "$0" >&2; exit 1 ;;
esac

log()  { printf '\033[1;34m==>\033[0m %s\n' "$*"; }
warn() { printf '\033[1;33mWarning:\033[0m %s\n' "$*" >&2; }
err()  { printf '\033[1;31mError:\033[0m %s\n' "$*" >&2; exit 1; }
run()  { if [[ $DRY_RUN -eq 1 ]]; then printf '   (dry-run) %s\n' "$*"; else eval "$*"; fi; }
# A condition a real run must meet. A dry run only warns, so it still shows the steps.
must() { if [[ $DRY_RUN -eq 1 ]]; then warn "$1 A real run stops here."; else err "$1"; fi; }

# GitHub API call. The token reaches curl on stdin, not in its arguments, where
# other users of the host could read it; -f makes an HTTP error fail the call.
github_api() {
  printf 'header = "Authorization: token %s"\n' "$GITHUB_TOKEN" |
    curl -fsS --config - -X "$1" "https://api.github.com/repos/${REPO}/$2"
}

# --- Load token ---
if [[ -z "${GITHUB_TOKEN:-}" && -f "$HOME/.gvbc_token.env" ]]; then
  # shellcheck disable=SC1091
  source "$HOME/.gvbc_token.env"
fi
GITHUB_TOKEN="${GITHUB_TOKEN:-${GH_TOKEN:-}}"

# --- Preflight checks ---
[[ -n "${GITHUB_TOKEN:-}" ]] || err "GITHUB_TOKEN is not set (check ~/.gvbc_token.env)"

branch="$(git rev-parse --abbrev-ref HEAD)"
[[ "$branch" == "main" ]] || err "Run from the main branch (current: $branch)"

if [[ -n "$(git status --porcelain)" ]]; then
  err "Working tree has uncommitted changes. Commit or stash them first."
fi

# --- Read the current version from the root manifest ---
VERSION="$(grep -m1 -E '^version = ' "$ROOT_MANIFEST" | sed -E 's/.*"([0-9]+\.[0-9]+\.[0-9]+)".*/\1/')"
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || err "Could not read a semver version from $ROOT_MANIFEST"
MAJOR="${VERSION%%.*}"
REST="${VERSION#*.}"
MINOR="${REST%%.*}"
PATCH="${VERSION##*.}"

CUR_TAG="v${VERSION}"
RELEASE_BRANCH="release/${MAJOR}.${MINOR}"
NEXT_PATCH=$((PATCH + 1))
NEXT_VERSION="${MAJOR}.${MINOR}.${NEXT_PATCH}"
VERSION_RE="${VERSION//./\\.}"

# The version crate is what the client reports, and step 4 rewrites the two
# crates' lines in Cargo.lock; another crate with the same version would be
# rewritten too.
if [[ "$(grep -m1 -E '^version = ' "$VERSION_MANIFEST")" != "version = \"${VERSION}\"" ]]; then
  must "$VERSION_MANIFEST does not have version ${VERSION}, so the client would report another version than the tag."
fi
lock_lines="$(grep -c -x -F "version = \"${VERSION}\"" Cargo.lock || true)"
if [[ "$lock_lines" != 2 ]]; then
  must "Cargo.lock has ${lock_lines} lines with version ${VERSION}, not 2 (openethereum and parity-version)."
fi

# --- Require finalized release notes on main ---
# Write the release notes on main before releasing so the merge carries them
# to release/X.Y as well. Notes committed only on release/X.Y never reach main
# and can make the next main -> release/X.Y merge conflict.
CHANGELOG_HEADING="$(grep -m1 -E "^## .*v${VERSION_RE}([^0-9.]|$)" CHANGELOG.md || true)"
if [[ -z "$CHANGELOG_HEADING" ]]; then
  must "CHANGELOG.md has no entry for ${CUR_TAG}. Finalize the release notes on main first."
elif [[ "$CHANGELOG_HEADING" == *[Uu]nreleased* ]]; then
  must "CHANGELOG.md still marks ${CUR_TAG} as unreleased. Finalize the release notes on main first."
fi

log "Current version: ${CUR_TAG} (unstable on main)"
log "Release branch:  ${RELEASE_BRANCH}"
log "Next dev cycle:  v${NEXT_VERSION} (unstable)"

# --- The release starts from what is on GitHub, and never moves a tag ---
# ls-remote only reads origin, so a dry run checks this too.
remote_main="$(git ls-remote origin refs/heads/main)" || err "Could not read origin (git ls-remote)"
remote_main="${remote_main%%[[:space:]]*}"
if [[ "$(git rev-parse main)" != "$remote_main" ]]; then
  must "main ($(git rev-parse --short main)) is not origin/main (${remote_main:0:9}). Pull, or review and push main first."
fi
if git rev-parse -q --verify "refs/tags/${CUR_TAG}" >/dev/null; then
  must "Tag ${CUR_TAG} already exists locally. If it was never pushed, delete it by hand (git tag -d ${CUR_TAG})."
fi
remote_tag="$(git ls-remote origin "refs/tags/${CUR_TAG}")" || err "Could not read origin (git ls-remote)"
[[ -z "$remote_tag" ]] || must "Tag ${CUR_TAG} is already on origin. A release never moves a published tag."

# Cleanup: always return to main on exit
cleanup() { git checkout main >/dev/null 2>&1 || true; }
trap cleanup EXIT

# Any failure stops the release: a conflict needs a person, and the branch is
# left as it was so the cleanup can return to main.
merge_main() {
  git merge --no-edit -S main && return 0
  git rev-parse -q --verify MERGE_HEAD >/dev/null && git merge --abort
  err "Merging main into ${RELEASE_BRANCH} failed (see the message above). Merge by hand, push ${RELEASE_BRANCH}, then rerun."
}

# --- 0) Fetch latest ---
log "[0/5] Fetch the latest from the remote"
run "git fetch origin --prune"
if [[ $DRY_RUN -eq 0 && "$(git rev-parse origin/main)" != "$(git rev-parse main)" ]]; then
  err "main is not origin/main after the fetch. Pull, or review and push main first."
fi

# --- 1) Prepare release/X.Y and merge main ---
log "[1/5] Merge main into ${RELEASE_BRANCH}"
if git show-ref --verify --quiet "refs/remotes/origin/${RELEASE_BRANCH}"; then
  run "git checkout -B \"$RELEASE_BRANCH\" \"origin/${RELEASE_BRANCH}\""
  run "merge_main"
else
  log "  ${RELEASE_BRANCH} does not exist; creating it from main"
  run "git checkout -B \"$RELEASE_BRANCH\" main"
fi

# --- 2) Delete any existing draft for this tag ---
# Before the tag push starts the release workflow, so an old draft cannot take
# the new build's files, and the draft the workflow creates is never deleted.
log "[2/5] Check for and delete an existing draft for ${CUR_TAG}"
if [[ $DRY_RUN -eq 0 ]]; then
  releases="$(github_api GET 'releases?per_page=100')" || err "Could not list the releases on GitHub (see the curl error above)"
  RID="$(CUR_TAG="$CUR_TAG" python3 -c 'import json, os, sys
for r in json.load(sys.stdin):
    if r.get("tag_name") == os.environ["CUR_TAG"] and r.get("draft"):
        print(r["id"]); break' <<<"$releases")" || err "Could not read the release list from GitHub"
  if [[ -n "$RID" ]]; then
    [[ "$RID" =~ ^[0-9]+$ ]] || err "Unexpected release id from GitHub: $RID"
    github_api DELETE "releases/${RID}" >/dev/null || err "Could not delete the draft ${RID} (see the curl error above)"
    echo "   Deleted the existing draft (${RID})"
  else
    echo "   No existing draft"
  fi
else
  echo "   (dry-run) Skipping draft check/delete"
fi

# --- 3) Tag the stable release and push (triggers the release workflow) ---
# A signed, annotated tag; the branch and the tag go up together or not at all,
# and nothing is forced.
log "[3/5] Create the signed tag ${CUR_TAG} on ${RELEASE_BRANCH} and push"
run "git tag -s \"$CUR_TAG\" -m \"Release ${CUR_TAG}\""
run "git push --atomic origin \"$RELEASE_BRANCH\" \"refs/tags/${CUR_TAG}\""

log "    The release workflow now builds ${CUR_TAG} with --features final and"
log "    creates a draft release. Review and publish it from the Releases page."

# --- 4) Advance main to the next development cycle (unstable) ---
log "[4/5] Bump main to v${NEXT_VERSION} for the next development cycle"
run "git checkout main"
# main is already unstable (no `final` feature), so only the version changes.
# Keep the root crate and the version crate in lock step.
run "sed -i -E 's/^version = \"${VERSION_RE}\"/version = \"${NEXT_VERSION}\"/' \"$ROOT_MANIFEST\""
run "sed -i -E 's/^version = \"${VERSION_RE}\"/version = \"${NEXT_VERSION}\"/' \"$VERSION_MANIFEST\""
# Keep Cargo.lock in sync so CI builds the new version without a lock mismatch.
# Only the two workspace crates (openethereum, parity-version) carry this
# version (checked above), so a direct, offline rewrite is safe and avoids
# re-resolving the old OpenEthereum git dependencies (which `cargo update` can
# fail on).
run "sed -i -E 's/^version = \"${VERSION_RE}\"\$/version = \"${NEXT_VERSION}\"/' Cargo.lock"
run "git add \"$ROOT_MANIFEST\" \"$VERSION_MANIFEST\" Cargo.lock"
run "git commit -S -m \"Begin next development cycle: v${NEXT_VERSION} unstable\""
run "git push origin main"

# --- 5) Done ---
log "[5/5] Done"
echo "   Released ${CUR_TAG} (stable, draft) from ${RELEASE_BRANCH}."
echo "   main is now v${NEXT_VERSION} (unstable)."
echo "   Review the draft on the GitHub releases page and publish it when ready."
