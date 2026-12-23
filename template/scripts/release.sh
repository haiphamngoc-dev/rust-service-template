#!/usr/bin/env bash
# Prepares a release: moves [Unreleased] in CHANGELOG.md under a new version,
# updates the comparison links, and sets the version in Cargo.toml.
# It changes files only; committing and tagging are left to you.
set -euo pipefail
cd "$(dirname "$0")/.."

version=${1:-}
if [[ ! $version =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
    echo "usage: release.sh <major.minor.patch>" >&2
    exit 1
fi
previous=$(sed -n 's/^## \[\([0-9][^]]*\)\].*/\1/p' CHANGELOG.md | head -1)
if [[ -n $previous ]]; then
    newest=$(printf '%s\n%s\n' "$previous" "$version" | sort -t. -k1,1n -k2,2n -k3,3n | tail -1)
    if [[ $version == "$previous" || $newest != "$version" ]]; then
        echo "$version is not newer than $previous" >&2
        exit 1
    fi
fi
if ! awk '/^## /{open = ($0 == "## [Unreleased]")} open && /^- /{found = 1} END{exit !found}' CHANGELOG.md; then
    echo "[Unreleased] in CHANGELOG.md has no entries" >&2
    exit 1
fi

repository=$(sed -n 's/^repository = "\(.*\)"$/\1/p' Cargo.toml)
repository=${repository%/}
repository=${repository%.git}
[[ $repository == *github.com/* ]] && base=$repository || base=$repository/-
if [[ -z $previous ]]; then
    link=$base/tags/v$version
    [[ $repository == *github.com/* ]] && link=$base/releases/tag/v$version
else
    link=$base/compare/v$previous...v$version
fi

awk -v version="$version" -v day="$(date +%F)" -v repository="$repository" -v base="$base" -v link="$link" '
    function links() {
        if (repository != "" && !linked) {
            print "[unreleased]: " base "/compare/v" version "...HEAD"
            print "[" version "]: " link
        }
        linked = 1
    }
    /^## \[Unreleased\]$/ { print; print ""; print "## [" version "] - " day; next }
    /^\[unreleased\]:/ { links(); next }
    /^\[[0-9]/ { links() }
    { print; blank = ($0 == "") }
    END { if (repository != "" && !linked) { if (!blank) print ""; links() } }
' CHANGELOG.md >CHANGELOG.md.tmp
mv CHANGELOG.md.tmp CHANGELOG.md

sed -i.bak "s/^version = \".*\"/version = \"$version\"/" Cargo.toml
rm Cargo.toml.bak
cargo update --workspace --quiet

cat <<MESSAGE
Prepared $version. Review the changes, then:
  git add CHANGELOG.md Cargo.toml Cargo.lock
  git commit -m "Release $version"
  git tag -a v$version -m "v$version"
MESSAGE
