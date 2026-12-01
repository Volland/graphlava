#!/usr/bin/env bash
# Turn a dedicated Ubuntu/Debian x86_64 machine into the fixed benchmark runner
# of ADR 0020 (labels `graphlava-bench` + `bench`, used by nightly.yml and the
# node.yml bench job). Run it on that machine as a normal user with sudo:
#
#   # on your laptop (needs `gh auth login` with admin on the repo):
#   gh api -X POST repos/Volland/graphlava/actions/runners/registration-token -q .token
#   # on the bench machine, within one hour of creating the token:
#   RUNNER_TOKEN=<token> bash setup-runner.sh
#
# Then, on your laptop: gh variable set GRAPHLAVA_BENCH_RUNNER --body true
set -euo pipefail

REPO_URL="${REPO_URL:-https://github.com/Volland/graphlava}"
RUNNER_DIR="${RUNNER_DIR:-$HOME/actions-runner}"
RUNNER_NAME="${RUNNER_NAME:-graphlava-bench-$(hostname -s)}"
: "${RUNNER_TOKEN:?set RUNNER_TOKEN to a registration token (see the header)}"

[ "$(uname -s)-$(uname -m)" = Linux-x86_64 ] || { echo "the bench runner must be Linux x86_64" >&2; exit 1; }

echo "== system packages (compilers, Java for the LUBM/BSBM generators, Docker for WatDiv, Python)"
sudo apt-get update
sudo apt-get install -y build-essential pkg-config curl git jq unzip \
  default-jre-headless python3 python3-venv python3-pip docker.io linux-tools-common cpufrequtils
sudo usermod -aG docker "$USER"

echo "== Rust (rustup, stable) and Node.js 22"
command -v rustup >/dev/null || curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
command -v node >/dev/null || { curl -fsSL https://deb.nodesource.com/setup_22.x | sudo -E bash -; sudo apt-get install -y nodejs; }

echo "== quiet machine: performance governor, no turbo, cache drop for cold runs"
echo 'GOVERNOR="performance"' | sudo tee /etc/default/cpufrequtils >/dev/null
sudo systemctl restart cpufrequtils || true
[ -e /sys/devices/system/cpu/intel_pstate/no_turbo ] && echo 1 | sudo tee /sys/devices/system/cpu/intel_pstate/no_turbo >/dev/null || true
[ -e /sys/devices/system/cpu/cpufreq/boost ] && echo 0 | sudo tee /sys/devices/system/cpu/cpufreq/boost >/dev/null || true
# nightly.sh calls `sudo -n tee /proc/sys/vm/drop_caches` before cold runs.
echo "$USER ALL=(root) NOPASSWD: /usr/bin/tee /proc/sys/vm/drop_caches" | sudo tee /etc/sudoers.d/graphlava-bench >/dev/null
sudo chmod 440 /etc/sudoers.d/graphlava-bench

echo "== GitHub Actions runner"
mkdir -p "$RUNNER_DIR" && cd "$RUNNER_DIR"
if [ ! -f config.sh ]; then
  ver=$(curl -fsSL https://api.github.com/repos/actions/runner/releases/latest | jq -r .tag_name | sed 's/^v//')
  curl -fsSL -o runner.tgz "https://github.com/actions/runner/releases/download/v$ver/actions-runner-linux-x64-$ver.tar.gz"
  tar xzf runner.tgz && rm runner.tgz
  sudo ./bin/installdependencies.sh
fi
./config.sh --unattended --replace --url "$REPO_URL" --token "$RUNNER_TOKEN" \
  --name "$RUNNER_NAME" --labels graphlava-bench,bench --work _work
sudo ./svc.sh install "$USER"
sudo ./svc.sh start

echo "== done. Log out and back in (docker group), then check the runner is Idle:"
echo "   gh api repos/Volland/graphlava/actions/runners -q '.runners[]|.name+\" \"+.status'"
