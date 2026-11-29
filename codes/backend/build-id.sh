#!/bin/sh
# Writes the short commit SHA to the file given as $2, reading the repository data copied to the
# directory given as $1 (the files .git/HEAD, .git/refs and .git/packed-refs).
# Dokploy clones the branch with git (depth 1) and keeps .git in the build context, so the
# deployed commit can be read without any value typed in the Dokploy UI.
# If no valid 40 character SHA is found, nothing is written and the backend reports "dev".
# This script never prints or reads secrets.
set -eu

src="$1"
out="$2"
sha=""

if [ -f "$src/HEAD" ]; then
  head=$(cat "$src/HEAD")
  case "$head" in
    "ref: "*)
      ref=${head#ref: }
      if [ -f "$src/$ref" ]; then
        sha=$(cat "$src/$ref")
      elif [ -f "$src/packed-refs" ]; then
        sha=$(grep " $ref\$" "$src/packed-refs" | cut -d' ' -f1 | head -n 1 || true)
      fi
      ;;
    *)
      sha=$head
      ;;
  esac
fi

if printf '%s' "$sha" | grep -Eq '^[0-9a-f]{40}$'; then
  printf '%s' "$sha" | cut -c1-7 > "$out"
  echo "build id: $(cat "$out")"
else
  echo "build id: no commit found in the build context, the backend will report dev"
fi
