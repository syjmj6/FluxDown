#!/bin/bash
cd /opt/cascade/agent-repo/repo || exit 1
REF="${1:-HEAD}"
hit() {
  local sym="$1"; local path="$2"; local name="$3"
  local n
  n=$(git grep -c "$sym" "$REF" -- $path 2>/dev/null | awk -F: '{s+=$NF} END {print s+0}')
  printf "%-26s %-34s %s\n" "$name" "$sym" "${n:-0}"
}
echo "FEATURE                    SYMBOL                             COUNT"
echo "---------------------------------------------------------------------"
hit grab_video             crates/downloads/src/pages/new_download.rs video-grab-desktop-ui
hit "api/v1/grab"          native/agent/src/gateway.rs                video-grab-agent-api
hit VideoGrabCard          web/src                                    video-grab-web-card
hit "fn grab"              native/cli/src                             video-grab-cli
hit new_download           crates/downloads/src/pages/new_download.rs new-download-page
hit effective_thread_limit crates/downloads/src                       thread-limit
hit group_panel            crates/downloads/src                       download-group
hit queue_manager          crates/downloads/src                       task-queue
hit manual_proxy_url       crates                                     proxy-settings
hit site_user_agent_rules  crates/settings/src                        ua-rules
hit "extensions/src/market" crates/extensions/src                     plugin-market
hit ComponentKind          crates/extensions/src/pages/managed_components.rs managed-components
hit "sync"                 native/agent/src/cloud                     cloud-sync-agent
hit SyncPlanRequired       crates                                     sync-403-panel
hit plan_purchase          crates                                     plan-purchase
hit "login"                native/agent/src/gateway.rs                auth-login
hit "command_palette"      crates/app/src                             command-palette-hook
hit "spawned"              crates/app/src                             process-exit-kill
hit tray                   crates/app/src                             tray
hit file_conflict          crates/downloads/src/pages                 file-conflict
hit download_name          crates/downloads/src/pages                 rename-rules
hit resume                 native/engine/src                          resume
hit "bt_"                  native/engine/src                          bt-download
hit offline                crates/offline/src                         offline-download
echo "---------------------------------------------------------------------"
echo "--- probe suspicious zeros ---"
echo "[command_palette crate files]"
git ls-tree -r --name-only $REF -- crates/command_palette/src | head -5
echo "[kill/spawn in app]"
git grep -n "kill\|spawn" $REF -- crates/app/src | grep -i "kill" | head -5
echo "[sync fns in agent cloud]"
git grep -n "pub async fn\|pub fn" $REF -- native/agent/src/cloud/client.rs | head -15
