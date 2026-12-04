#!/bin/bash
# Wait until a pull request's checks have ended (at most 30 minutes), then
# show them: tools/wait-checks.sh 172
for _ in $(seq 1 90); do
  sleep 20
  out=$(gh pr checks "$1" --json name,bucket --jq '.[] | "\(.bucket) \(.name)"' 2>/dev/null)
  # The first check, "platforms", decides which others run.
  [ "$(echo "$out" | grep -c .)" -ge 2 ] || continue
  echo "$out" | grep -q "^pending" && continue
  echo "$out"
  ! echo "$out" | grep -qE "^(fail|cancel)"
  exit
done
echo "Still running after 30 minutes:"
echo "$out"
exit 1
