#!/bin/sh
# Give every Jetson the same stable mDNS identity:
#   http://pulsar-rover.local:8080
#
# Run once per Jetson (safe to re-run): sudo bash setup-mdns.sh
# This does NOT change IP addressing, DHCP, WiFi, or start a hotspot.
set -eu

HOST_NAME="pulsar-rover"
API_PORT="8080"
AVAHI_CONF="/etc/avahi/avahi-daemon.conf"
SERVICE_FILE="/etc/avahi/services/controlhub.service"
NM_CONF="/etc/NetworkManager/NetworkManager.conf"
NSSWITCH="/etc/nsswitch.conf"

if [ "$(id -u)" -ne 0 ]; then
  echo "Run as root: sudo bash setup-mdns.sh" >&2
  exit 1
fi

echo "Configuring mDNS identity: ${HOST_NAME}.local"

# Avahi publishes the name; libnss-mdns lets Linux clients resolve it.
if ! command -v avahi-daemon >/dev/null 2>&1 ||
  ! dpkg-query -W -f='${Status}' libnss-mdns 2>/dev/null | grep -q "install ok installed"; then
  export DEBIAN_FRONTEND=noninteractive
  apt-get update
  apt-get install -y avahi-daemon libnss-mdns
fi

# Static hostname, so a new router or DHCP lease cannot change the mDNS name.
if command -v hostnamectl >/dev/null 2>&1; then
  hostnamectl set-hostname "$HOST_NAME"
else
  printf '%s\n' "$HOST_NAME" >/etc/hostname
fi

if grep -q '^127\.0\.1\.1' /etc/hosts; then
  sed -i "s/^127\.0\.1\.1.*/127.0.1.1 ${HOST_NAME}/" /etc/hosts
else
  printf '127.0.1.1 %s\n' "$HOST_NAME" >>/etc/hosts
fi

# NetworkManager may override the hostname from DHCP; keep ours fixed.
nm_changed=0
if [ -f "$NM_CONF" ]; then
  if grep -q '^\[main\]' "$NM_CONF"; then
    if grep -q '^hostname-mode=' "$NM_CONF"; then
      sed -i 's/^hostname-mode=.*/hostname-mode=none/' "$NM_CONF"
    else
      sed -i '/^\[main\]/a hostname-mode=none' "$NM_CONF"
    fi
  else
    printf '\n[main]\nhostname-mode=none\n' >>"$NM_CONF"
  fi
  nm_changed=1
fi

# Ensure .local names are resolved through mDNS on this host too.
if [ -f "$NSSWITCH" ] &&
  grep '^hosts:' "$NSSWITCH" | grep -q ' dns' &&
  ! grep '^hosts:' "$NSSWITCH" | grep -q mdns; then
  sed -i 's/^hosts:\(.*\) dns/hosts:\1 mdns4_minimal [NOTFOUND=return] dns/' "$NSSWITCH"
fi

if [ -f "$AVAHI_CONF" ]; then
  if grep -q '^host-name=' "$AVAHI_CONF"; then
    sed -i "s/^host-name=.*/host-name=${HOST_NAME}/" "$AVAHI_CONF"
  else
    sed -i "/^\[server\]/a host-name=${HOST_NAME}" "$AVAHI_CONF"
  fi
  if grep -q '^domain-name=' "$AVAHI_CONF"; then
    sed -i 's/^domain-name=.*/domain-name=local/' "$AVAHI_CONF"
  else
    sed -i '/^\[server\]/a domain-name=local' "$AVAHI_CONF"
  fi
  # Rover clients use IPv4; avoid AAAA records that can win resolution but
  # point at unreachable link-local addresses on their network.
  if grep -q '^use-ipv6=' "$AVAHI_CONF"; then
    sed -i 's/^use-ipv6=.*/use-ipv6=no/' "$AVAHI_CONF"
  else
    sed -i '/^\[server\]/a use-ipv6=no' "$AVAHI_CONF"
  fi

  # Docker/ZeroTier/NVIDIA gadget interfaces are not rover LANs. Excluding
  # them keeps the published address reachable from the rover network.
  virtual_ifaces=$(
    ip -o link show 2>/dev/null |
      awk -F': ' '{print $2}' |
      cut -d@ -f1 |
      grep -E '^(docker|br-|veth|l4tbr0|zt|virbr)' |
      paste -sd, -
  )
  if [ -n "$virtual_ifaces" ]; then
    if grep -q '^deny-interfaces=' "$AVAHI_CONF"; then
      sed -i "s|^deny-interfaces=.*|deny-interfaces=${virtual_ifaces}|" "$AVAHI_CONF"
    else
      sed -i "/^\[server\]/a deny-interfaces=${virtual_ifaces}" "$AVAHI_CONF"
    fi
  fi
fi

# Advertise the driver's HTTP port as a discoverable service as well.
mkdir -p /etc/avahi/services
cat >"$SERVICE_FILE" <<EOF
<!DOCTYPE service-group SYSTEM "avahi-service.dtd">
<service-group>
  <name replace-wildcards="yes">ControlHub on %h</name>
  <service>
    <type>_http._tcp</type>
    <port>${API_PORT}</port>
  </service>
</service-group>
EOF

if command -v ufw >/dev/null 2>&1 && ufw status 2>/dev/null | grep -q '^Status: active'; then
  ufw allow 5353/udp comment 'ControlHub mDNS' >/dev/null
fi

if command -v systemctl >/dev/null 2>&1; then
  systemctl unmask avahi-daemon.service >/dev/null 2>&1 || true
  systemctl enable avahi-daemon.service >/dev/null 2>&1 || true
  systemctl restart avahi-daemon.service
  if [ "$nm_changed" -eq 1 ]; then
    systemctl restart NetworkManager.service
    echo "NetworkManager reloaded to keep the hostname fixed (brief link interruption)."
  fi
else
  service avahi-daemon restart >/dev/null 2>&1 || true
fi

echo
echo "mDNS name: ${HOST_NAME}.local (port ${API_PORT})"
if command -v avahi-resolve-host-name >/dev/null 2>&1; then
  avahi-resolve-host-name "${HOST_NAME}.local" || true
fi
echo "In Panels choose Local and run the healthcheck."
echo "If this client cannot resolve .local, use Remote with the rover's IP."
