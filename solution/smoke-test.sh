#!/usr/bin/env bash
# Adds, searches, updates and deletes one record through the running application.
set -euo pipefail
WEB=${1:-http://127.0.0.1:30001}
SEARCH=${2:-http://127.0.0.1:30002}
NAME="smoke o'test $$"

check() { # description, expected text, curl arguments
  local what=$1 want=$2 body; shift 2
  body=$(curl -fsS "$@") || { echo "FAIL $what (request)"; exit 1; }
  [[ $body == *"$want"* ]] || { echo "FAIL $what"; exit 1; }
  echo "ok   $what"
}

check add               'added to Phonebook successfully' "$WEB/add" --data-urlencode "username=$NAME" -d phonenumber=111
check search            '<b>111</b>'                      "$SEARCH" --data-urlencode "username=$NAME"
check update            'is updated successfully'         "$WEB/update" --data-urlencode "username=$NAME" -d phonenumber=222
check search-updated    '<b>222</b>'                      "$SEARCH" --data-urlencode "username=$NAME"
check injection-search  'No Result'                       "$SEARCH" --data-urlencode "username=zzz' OR '1'='1"
check injection-delete  'does not exist'                  "$WEB/delete" --data-urlencode "username=zzz' OR '1'='1"
check wildcard-delete   'does not exist'                  "$WEB/delete" --data-urlencode "username=%"
check delete            'is deleted from the phonebook'   "$WEB/delete" --data-urlencode "username=$NAME"
check search-deleted    'No Result'                       "$SEARCH" --data-urlencode "username=$NAME"
