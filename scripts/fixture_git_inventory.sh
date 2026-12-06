#!/bin/sh
# Supply the tracked fixture files requested by a copied checker.
if [ "${1:-}" != ls-files ] || [ ! -f .fixture-tracked ]; then
  printf 'fixture inventory only supports git ls-files in a prepared directory\n' >&2
  exit 2
fi
shift

while IFS= read -r path; do
  if [ "$#" -eq 0 ]; then
    printf '%s\n' "$path"
    continue
  fi
  for pattern do
    case "$path" in
      $pattern) printf '%s\n' "$path"; break ;;
    esac
  done
done < .fixture-tracked
