#!/usr/bin/env bash
# Creates crates/<name> from templates/module and wires it into the application.
set -euo pipefail
cd "$(dirname "$0")/.."

name=${1:-}
if [[ ! $name =~ ^[a-z][a-z0-9_]{1,30}$ ]]; then
    echo "usage: new-module.sh <name>   (lowercase letters, digits and _)" >&2
    exit 1
fi
# Names that clash with Rust, this workspace, or SQL once there is a schema.
case $name in
all | app | example | group | order | pg_* | public | server | table | test | user | core | std | alloc)
    echo "\"$name\" is reserved; pick another, for example a plural" >&2
    exit 1
    ;;
abstract | as | async | await | become | box | break | const | continue | crate | do | dyn | else | enum | \
    extern | false | final | fn | for | gen | if | impl | in | let | loop | macro | match | mod | move | \
    mut | override | priv | pub | ref | return | self | static | struct | super | trait | true | try | \
    type | typeof | unsafe | unsized | use | virtual | where | while | yield)
    echo "\"$name\" is a Rust keyword; pick another" >&2
    exit 1
    ;;
esac
if [[ -e crates/$name ]] || grep -q "^${name//_/[-_]} = " Cargo.toml; then
    echo "\"$name\" is already a module or a dependency" >&2
    exit 1
fi
# deny.toml bans by name, so it would hit a library of the same name as well.
if [[ -f Cargo.lock ]] && grep -Eq "^name = \"${name//_/[-_]}\"$" Cargo.lock; then
    echo "\"$name\" is the name of a library in Cargo.lock; pick another" >&2
    exit 1
fi

# Check every place first, so that a failure changes nothing.
require() { # file, pattern
    grep -qF -- "$2" "$1" || {
        echo "cannot find \"$2\" in $1; nothing was changed" >&2
        exit 1
    }
}
require Cargo.toml 'platform = { path'
require crates/server/Cargo.toml 'platform.workspace'
require deny.toml '# new-module: deny'
require crates/server/src/lib.rs '// new-module: routes'

# Adds a line above the first one matching a pattern.
insert() { # file, pattern, line
    awk -v pattern="$2" -v line="$3" \
        'index($0, pattern) && !done { print line; done = 1 } { print }' "$1" >"$1.tmp"
    mv "$1.tmp" "$1"
}

cp -R templates/module "crates/$name"
find "crates/$name" -type f -exec sed -i.bak "s/example/$name/g" {} +
find "crates/$name" -name '*.bak' -delete

insert Cargo.toml 'platform = { path' "$name = { path = \"crates/$name\" }"
insert crates/server/Cargo.toml 'platform.workspace' "$name.workspace = true"
insert deny.toml '# new-module: deny' "    { crate = \"$name\", wrappers = [\"server\"] },"
insert crates/server/src/lib.rs '// new-module: routes' "let modules = modules.merge($name::routes());"
cargo fmt

echo "Created crates/$name, connected to the application. Each file says what belongs in it."
