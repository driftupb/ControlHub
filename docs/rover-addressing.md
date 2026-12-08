# Rover addressing

Panels' **Local** tab uses `http://pulsar-rover.local:8080`. This is an mDNS
name published by the Jetson itself, so it works on any router network without a
static IP, a DHCP reservation, or a self-started WiFi hotspot.

## One-time setup per Jetson

From the repository root on the Jetson:

```sh
sudo bash setup-mdns.sh
```

The script is idempotent and:

- installs `avahi-daemon` and `libnss-mdns` if needed;
- sets the static hostname to `pulsar-rover` and stops NetworkManager from
  overwriting it from DHCP (`hostname-mode=none`);
- publishes `pulsar-rover.local` and an `_http._tcp` service on port 8080 over
  IPv4, excluding Docker/ZeroTier/NVIDIA gadget interfaces so the advertised
  address is the rover LAN address;
- allows UDP 5353 through `ufw` if the firewall is active;
- restarts Avahi and, when its configuration changed, NetworkManager (a brief
  network interruption during setup).

It does **not** change IP addresses, DHCP, WiFi connections, or start a hotspot.

Verify on the Jetson:

```sh
hostnamectl
avahi-resolve-host-name pulsar-rover.local
getent hosts pulsar-rover.local
```

Then join the rover's network in Panels, choose **Local**, and run the
healthcheck. It expects `/api/health` to identify a `pulsar-rover` service.

## Docker

Compose uses `network_mode: host`, so run `setup-mdns.sh` on the **host**, not
inside the container. The host's Avahi advertises the container's API on port
8080. The driver binds `0.0.0.0:8080`, so the IP behind the mDNS name is the
Jetson's address on whichever network it is connected to.

## Client caveats

`.local` resolution is provided by the client OS (mDNS/Bonjour). Most desktop
browsers and recent Android versions resolve it; some clients with Private DNS
or restricted WebViews do not. In that case use the **Remote** tab and enter the
rover's IP on the current network (check it on the Jetson with `ip -4 addr`).
The Remote URL and mode are saved in localStorage.

The optional hotspot (`--hotspot`) is not started automatically. If enabled
manually, the mDNS name still resolves because Avahi advertises on that
interface too.
