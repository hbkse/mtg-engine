#!/usr/bin/env bash
# Which cards a workflow checks, as GitHub step outputs, from everything
# changed since the last commit that passed (scripts/card_test_groups.py
# affected). No such commit in HEAD's history: everything.
#
# Usage: scripts/ci/card-plan.sh ci | release
#   (GH_TOKEN, GITHUB_REPOSITORY, GITHUB_REF; CARD_PLAN_BASE=<commit> instead
#   of looking the commit up)
#
#   ci (ci.yml): since the last commit CI passed on on main; on another
#   branch, since it left main.
#     tests          cargo's `--test <binary>` arguments; empty: nothing to run
#     cards_set      CARDS_SET for smoke_all_cards; empty: every card
#     changed_since  CARDS_SINCE for the sweeps over the changed cards; empty:
#                    no card's own file changed, or more than 1,000 did, too
#                    many for one job: a release runs queries_agreement over
#                    them, in parts, and whoever pushes them runs
#                    smoke_all_cards with CARDS_SINCE by hand
#   release (publish.yml): since the last release (its tag, v0.2.<n>).
#     parts          queries_agreement's CARDS_PART values, a JSON list ([]:
#                    nothing it plays changed)
#     cards_set      its CARDS_SET; empty: every card
set -euo pipefail
cd "$(dirname "$0")/../.."

usage="usage: card-plan.sh ci | release"
mode=${1:?$usage}
base=${CARD_PLAN_BASE:-}
if [[ -z $base ]]; then
  case $mode in
    ci)
      if [[ ${GITHUB_REF:-} == refs/heads/main ]]; then
        base=$(gh api "repos/$GITHUB_REPOSITORY/actions/workflows/ci.yml/runs?branch=main&status=success&per_page=1" \
          --jq '.workflow_runs[0].head_sha // empty')
      else
        base=$(git merge-base HEAD origin/main)
      fi ;;
    release) base=$(git describe --tags --match 'v0.2.*' --abbrev=0 2>/dev/null || true) ;;
    *) echo "$usage" >&2; exit 2 ;;
  esac
fi
if [[ -n $base ]] && ! git merge-base --is-ancestor "$base" HEAD; then
  base=""
fi
if [[ -n $base ]]; then
  plan=$(python3 scripts/card_test_groups.py affected --base "$base")
  changed=$(git diff --name-only --diff-filter=d "$base" -- 'crates/cards/sets/*/src/defs/*.rs')
else
  plan=$(python3 scripts/card_test_groups.py affected Cargo.toml)
  changed=""
fi
count=$(grep -c . <<<"$changed" || true)
echo "cards to check since ${base:-the beginning}: $plan, $count card files changed" >&2
if [[ $mode == ci ]] && ((count > 1000)); then
  echo "the changed cards' own sweeps are left to a release: $count is too many" >&2
  changed=""
fi

PLAN=$plan MODE=$mode CHANGED_SINCE=${changed:+$base} python3 - <<'PY'
import json
import os

plan = json.loads(os.environ['PLAN'])
sets = plan['cards_set'] or ''
print('cards_set=' + sets)
if os.environ['MODE'] == 'ci':
    print('tests=' + ' '.join(f'--test {b}' for b in plan['binaries']))
    print('changed_since=' + os.environ['CHANGED_SINCE'])
else:
    # Every card takes one of GitHub's machines over three hours: ten parts;
    # else a part for every ten sets.
    n = -(-len(sets.split(',')) // 10) if sets else 10
    n = min(n, 10) if 'cards_checks' in plan['binaries'] else 0
    print('parts=' + json.dumps([f'{k}/{n}' for k in range(n)]))
PY
