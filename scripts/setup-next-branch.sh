#!/usr/bin/env bash
# One-off repo settings for batching through `next` (CONTRIBUTING.md,
# "Batching through next"). Needs an admin `gh` login, so Paul runs it
# locally; cloud sessions can't change repo settings. Safe to run again.
#  - allow auto-merge, and merge commits (only the next -> main batch PR uses them)
#  - a ruleset for next: PRs only, CI gates required, no approval needed,
#    squash for build PRs and merge commits for the main -> next sync
#  - PRs into next must be up to date with next before they merge, so two
#    builds that pass alone can't break next together. GitHub's merge queue
#    isn't offered on user-owned repos, so .github/workflows/update-behind-prs.yml
#    brings auto-merge PRs up to date and re-runs CI on them instead.
#  - add "merge" to main's allowed merge methods, for the batch PR
set -euo pipefail
API="repos/$(gh api 'repos/{owner}/{repo}' --jq .full_name)"
ME="$(gh api user --jq .id)"

gh api -X PATCH "$API" -F allow_auto_merge=true -F allow_merge_commit=true -F allow_update_branch=true \
  --jq '"auto-merge: \(.allow_auto_merge), merge commits: \(.allow_merge_commit), update branch: \(.allow_update_branch)"'

if ! gh api "$API/branches/next" --silent 2>/dev/null; then
  sha="$(gh api "$API/git/ref/heads/main" --jq .object.sha)"
  gh api -X POST "$API/git/refs" -f ref=refs/heads/next -f sha="$sha" --silent
  echo "created next from main"
fi

ruleset="$(cat <<JSON
{"name":"next (integration)","target":"branch","enforcement":"active",
 "conditions":{"ref_name":{"include":["refs/heads/next"],"exclude":[]}},
 "bypass_actors":[{"actor_id":$ME,"actor_type":"User","bypass_mode":"pull_request"}],
 "rules":[{"type":"deletion"},{"type":"non_fast_forward"},
  {"type":"pull_request","parameters":{"allowed_merge_methods":["squash","merge"],
    "dismiss_stale_reviews_on_push":false,"require_code_owner_review":false,
    "require_last_push_approval":false,"required_approving_review_count":0,
    "required_review_thread_resolution":false}},
  {"type":"required_status_checks","parameters":{"strict_required_status_checks_policy":true,
    "do_not_enforce_on_create":true,"required_status_checks":[
      {"context":"gates (ubuntu-latest)","integration_id":15368},
      {"context":"gates (windows-latest)","integration_id":15368}]}}]}
JSON
)"
id="$(gh api "$API/rulesets" --jq '.[] | select(.name == "next (integration)") | .id')"
if [[ -n "$id" ]]; then
  gh api -X PUT "$API/rulesets/$id" --input - --silent <<<"$ruleset"; echo "updated next ruleset"
else
  gh api -X POST "$API/rulesets" --input - --silent <<<"$ruleset"; echo "created next ruleset"
fi

# Main's ruleset: allow merge commits next to squash, for the batch PR only.
main_id="$(gh api "$API/rulesets" --jq '.[] | select(.name == "Default Rules") | .id')"
gh api "$API/rulesets/$main_id" \
  | jq '{name, target, enforcement, conditions, bypass_actors,
         rules: [.rules[] | if .type == "pull_request"
           then .parameters.allowed_merge_methods = (.parameters.allowed_merge_methods + ["merge"] | unique)
           else . end]}' \
  | gh api -X PUT "$API/rulesets/$main_id" --input - --silent
echo "main ruleset now allows squash and merge commits"
