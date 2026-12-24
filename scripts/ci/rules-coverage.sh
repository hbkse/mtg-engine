#!/usr/bin/env bash
# CI's rules-citation check (`examples/rules_coverage.rs`): no citation
# names a rule that doesn't exist (`--bogus` prints nothing), and every
# in-scope rule is cited or listed in rules/SKIPPED.md (`--with-skipped`
# reports "Neither cited nor skipped: 0", with no complaint about
# SKIPPED.md and no bogus citation).
set -euo pipefail
cd "$(dirname "$0")/../.."

cargo build -q --example rules_coverage
bogus=$(cargo run -q --example rules_coverage -- --bogus)
if [[ -n $bogus ]]; then
  echo "error: citations that don't match any rule (rules_coverage --bogus):" >&2
  echo "$bogus" >&2
  exit 1
fi

summary=$(cargo run -q --example rules_coverage -- --with-skipped)
echo "$summary" | sed -n '1,4p'
neither=$(echo "$summary" | sed -n 's/^Neither cited nor skipped: \([0-9]*\).*/\1/p')
if [[ -z $neither ]]; then
  echo "error: rules_coverage --with-skipped printed no 'Neither cited nor skipped' line" >&2
  exit 1
fi
problems=$(echo "$summary" | grep -E "^SKIPPED.md lists|citation\(s\) don't match" || true)
if [[ $neither != 0 || -n $problems ]]; then
  echo "error: $neither in-scope rule(s) neither cited nor in rules/SKIPPED.md" \
    "(cargo run --example rules_coverage -- --missing <section> --with-skipped)" >&2
  [[ -z $problems ]] || echo "$problems" >&2
  exit 1
fi
echo "rules coverage: no bogus citation, every in-scope rule cited or skipped"
