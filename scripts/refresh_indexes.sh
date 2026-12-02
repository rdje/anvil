#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
knowledge-map/scripts/gen_knowledge_map.sh
python3 scripts/gen_task_index.py
python3 scripts/gen_dev_notes_index.py
