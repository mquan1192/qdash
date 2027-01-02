# qdash on the web host

How qdash fits the QHome web host's site contract. qdash's id on the host is
`dashboard`, its address `https://qhome.cloud/`, its unit `qdash.service`.
qdash agents never install, start or change anything on the host; this page
is for the host owner. Release files and their verification:
[release/README.md](../../release/README.md).

## Layout

| Path | What | Mode at run time |
|---|---|---|
| `/opt/dashboard/releases/<tag>/` | one unpacked release (`qdash-vX.Y.Z/` of the archive), e.g. `/opt/dashboard/releases/v1.0.0/qdash` | read-only |
| `/opt/dashboard/current` | symlink to the running release folder | read-only |
| `/etc/qdash/qdash.toml` | the config (`qdash check-config` before every change) | read-only |
| `/var/lib/dashboard/` | `data_dir`: the last good copy of every data source; with sign-in on also `accounts/` and `accounts-copy/`, people's own data that nobody can fetch again: back them up | the only writable path |
| `/etc/qhome/sites.env` | site addresses for every site on the host (`EnvironmentFile`) | read-only |
| `/etc/qhome/dashboard.env` | optional, qdash's own variables (`EnvironmentFile=-`); a secret is needed only for sign-in (below) | read-only, `chmod 600` |
| `/etc/qhome/sites.json` | the site list (`sites_file`); **path to be confirmed by the host owner** | read-only |

The release folder holds no state and works from any path: the binary has its
web files built in, and every path it uses comes from the config. Logs go to
standard output (journald). Install and roll back by switching the symlink:

```sh
ln -sfn /opt/dashboard/releases/v1.1.1 /opt/dashboard/current.new
mv -T /opt/dashboard/current.new /opt/dashboard/current
systemctl restart qdash.service
```

Old release folders: `prune-releases.sh /opt/dashboard/releases` (dry run
first; see release/README.md).

## Config on the host

The keys that differ from `config/example/qdash.toml`:

```toml
listen = "127.0.0.1:8080"              # loopback only; QDASH_LISTEN overrides
public_origin = "https://qhome.cloud"
data_dir = "/var/lib/dashboard"
trusted_proxies = ["127.0.0.1", "::1"] # X-Forwarded-For is read only from these peers
sites_file = "/etc/qhome/sites.json"
```

The apps that have moved to their own host name name their site:
`site = "khk"` (astrology), `site = "qlaw"` (law), `site = "qstock"` (stocks),
`site = "health"` (health).

## Site addresses

qdash reads two kinds of variables from its environment (from
`/etc/qhome/sites.env`); `<ID>` is the site id in upper case with `-` as `_`:

- `QHOME_URL_<ID>`: the public `https://` address of a site. For an app with
  `site = "<id>"` it wins over the site list and the app's own `href`.
  Anything other than an `https://` address is ignored with a warning.
- `QHOME_LOCAL_<ID>`: the site's address on the host. When it is set, the
  app's status check asks `<local>/healthz` instead of the public address
  (plain `http://` is allowed for these checks only). This address is never
  shown on a page, in an `/api/*` answer, in the service worker or in a log
  line; a bad value is reported by the variable's name only.

Other variables of the file (the AI service, other sites' own) are not read.

## Site list

`sites_file` names a JSON file in the host's format:

```json
{ "version": 1,
  "sites": [ { "id": "qlaw", "name": "QLaw", "description": "Tra cứu văn bản pháp luật Việt Nam",
               "icon": "scale", "url": "https://law.qhome.cloud/", "access": false } ] }
```

- An app that names a site takes its link from `QHOME_URL_<ID>`, else the
  list's `url`, else its own `href`, and keeps its own names, hints and icon
  in both languages. With a link from the list or the variable, its check
  asks that site's `/healthz`.
- A public site that no app names is added after the own apps ("QHome"
  group): its name as given, its icon mapped (`scale`, `yin-yang`, `chart`,
  `heart` to the QLaw, QMystic, QStock and QHealth marks, anything else to a generic app mark),
  its Vietnamese description as the Vietnamese tooltip. English pages show
  its name and address only. An entry with `"public": false`, an id the
  config already uses, or qdash's own address is not added.
- `"access": true` adds "Cần đăng nhập" / "Needs sign-in" to the tile's
  tooltip.
- The file is read at start and on every config reload. qdash watches only
  `qdash.toml`; after changing the list, send `SIGHUP`
  (`systemctl reload qdash.service`).
- A missing, unreadable or invalid file, or an unknown `version`, is one
  warning in the log; the configured apps stay as they are and `/healthz`
  is not affected. A bad entry (no name, not `https://`, a bad id, listed
  twice) is skipped with a warning.

## Data sources

qdash asks every publisher itself (`mode = "native"`, the only mode since
1.4.0); no other job, script or feed server is needed. A config that still
names the old feed files is refused by 1.4.0 with exit 2, and 1.3.0 refuses
the new one: **switch the binary and the config together**, also on a
rollback.

Outgoing HTTPS from the host, all on port 443:

| Source | Hosts |
|---|---|
| weather | `api.open-meteo.com`, `air-quality-api.open-meteo.com` |
| markets | `portal.vietcombank.com.vn`, `edge-api.pnj.io`, `giaxanghomnay.com` |
| news | `news.google.com`, `vnexpress.net`, `thanhnien.vn`, `tuoitre.vn`, `dantri.com.vn` |
| Đu đỉnh | `www.youtube.com` |
| lunar day | the address of `sources.almanac` |
| sign-in (only when on) | the host of `QID_ISSUER`, by default `id.qhome.cloud` |

Before switching to a new release or config, ask each source once. It writes
nothing and does not need the server to stop:

```sh
/opt/dashboard/releases/v1.4.0/qdash check-sources --config /etc/qdash/qdash.toml.new
```

One line per address, `ok` or `FAIL`, and exit 1 when any failed. A source
that needs several addresses (`news`) still works while one newspaper is
down.

An address of a source can be replaced with `urls = { name = "https://..." }`:

- `[sources.weather]`: `forecast`, `air`
- `[sources.markets]`: `usd`, `gold`, `fuel`
- `[sources.news]`: `cafef`, `vnexpress-thoi-su`, `vnexpress-kinh-doanh`,
  `thanhnien-home`, `thanhnien-kinh-te`, `thanhnien-thoi-su`,
  `tuoitre-kinh-doanh`, `tuoitre-thoi-su`, `dantri-thoi-su`,
  `dantri-kinh-doanh`, `vnexpress-the-gioi`, `dantri-the-gioi`,
  `thanhnien-the-gioi`, `tuoitre-the-gioi`

The 30-day price history is kept in `data_dir`; it starts empty on a new host
and a price shows its chart once it has two days.

## Monitoring

`GET /api/sources` tells how every source stands: states, ages and kinds of
error, never a value or an address; `GET /api/status` tells the same for the
apps. A monitor outside the house that reads both every few minutes also sees
when the page itself is gone. QHome's own one is kept with the host's
operations files; it reads the fields below, so they keep their names and
meaning. In JSONPath, for `/api/sources`:

- `$.disk_ok`: `false` when the last copy of a source did not reach
  `data_dir` (disk full, wrong owner); the page keeps working, but a restart
  would lose the value and the price history. `$.ok` is `false` too
- `$.ok`: `true` while every source is fresh and neither it nor one of its
  addresses (`parts`: the dollar, gold, petrol, air quality...) has failed twice
  in a row; of the newspapers, fewer than half may be down
- `$.sources[?(@.id=='markets')].parts.gold.failures.first()`: failed answers in
  a row of one address
- `$.sources[?(@.id=='markets')].state.first()`: one source

For `/api/status`: `$.checker.state` (`ok`, `starting`, `stale`) and, in
`$.services`, `id` and `state` (`up`, `slow`, `down`, `unknown`); `$.summary`
counts them.

## HSTS

`hsts_max_age_s` is off by default. A browser that has seen it refuses plain
`http://` and a bad certificate for that long, and it cannot be taken back.
Turn it on only when the home network, too, reaches qdash with a valid
certificate and the address has been stable for a few days. Start with `300`,
then raise it.

## Unit

An example; the host's drop-in (`qdash.service.d/`) adds `MemoryMax` and
`CPUWeight` from the site declaration, so they are not set here.

```ini
[Unit]
Description=qdash, the QHome home page
After=network-online.target
Wants=network-online.target

[Service]
Type=exec
User=dashboard
Group=dashboard
EnvironmentFile=/etc/qhome/sites.env
EnvironmentFile=-/etc/qhome/dashboard.env
ExecStart=/opt/dashboard/current/qdash serve --config /etc/qdash/qdash.toml
ExecReload=/bin/kill -HUP $MAINPID
Restart=on-failure
RestartSec=2
# exit 2 is an invalid config: restarting does not help; fix the file
RestartPreventExitStatus=2
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
PrivateTmp=true
PrivateDevices=true
ReadWritePaths=/var/lib/dashboard

[Install]
WantedBy=multi-user.target
```

`dashboard` is a system user without a login shell that owns
`/var/lib/dashboard`. The listen address comes from the config
(`127.0.0.1:8080`).

## Sign-in (1.9.0, off by default)

`[account] enabled = true` plus three variables in `/etc/qhome/dashboard.env`;
a change needs a restart. Without the variables qdash logs which one is
missing and serves everyone as a guest.

| Variable | Value |
|---|---|
| `QID_CLIENT_ID` | `dashboard` |
| `QID_CLIENT_SECRET` | from the sign-in service, copied on the host, never through a chat |
| `QID_REDIRECT_URL` | `https://qhome.cloud/auth/callback`, exactly as registered |

Sign-in works at the address in `QID_REDIRECT_URL` only. Any other name that
reaches this server, such as a test host under `qhome.cloud`, has to go first:
somebody already signed in at another QHome site would be sent from there to
the sign-in service and end at "Đăng nhập chưa xong" on every visit.

A sign-in from another QHome site is asked about in a hidden frame of the
sign-in service (`qid-client`, from 0.3.0), so the page stays; qdash's policy lets
that frame through. `QID_SILENT=off` in the same file turns the frame off, and
the page goes there and back as before 1.10.0. A reverse proxy must not add or
replace `Content-Security-Policy` or `X-Frame-Options` on `/auth/silent-done`.

`button = true` shows guests the sign-in button; until then sign-in works at
`/auth/login`. What is stored, per account and without an e-mail address:

- `accounts/<id>.json`: the zodiac animal and the pet's name;
- `accounts-copy/<yyyy-mm-dd>/`: one copy a day, seven kept. "Delete my data"
  removes the copies too.

Sessions live in memory: a restart signs people in again by itself on their
next visit. To turn sign-in off, set `enabled = false` and restart; the files
stay. `vendor/qid-client` is copied from the `qid` repository and never edited
here (`vendor/qid-client/NGUON.txt` names the commit).

## Contract check

| Contract item | qdash |
|---|---|
| own unit and user, not root | the unit above |
| loopback only, port 8080 | `listen = "127.0.0.1:8080"` (the default) |
| `MemoryMax`, `CPUWeight` | the host's drop-in; qdash's budget is RSS ≤ 80 MB at peak |
| `GET /healthz` 200 when ready | answers `200 ok` as soon as the router serves; the data sources fill in the background from the copy in `data_dir` |
| at `/` of its own host name | yes; no path prefix |
| starts at boot, `Restart=on-failure` | the unit above; a restart is safe: the socket is bound with `SO_REUSEADDR`, data files are written to a temporary file and renamed, `SIGTERM` lets open requests finish within 5 s |
| releases and `current` symlink, rollback by one switch | layout above |
| writes only `/var/lib/dashboard` | `data_dir`; nothing else is written |
| addresses from `sites.env`, no fixed IP or host name | `QHOME_URL_<ID>`, `QHOME_LOCAL_<ID>` above |
| one page for a monitor | `GET /api/sources` above |
| secrets in `/etc/qhome/dashboard.env` | `QID_CLIENT_SECRET`, only with sign-in on |
| own security headers | CSP with a script hash, `nosniff`, `Referrer-Policy`, and the rest, on every answer |
| cookies without `Domain=` | the only cookie, `qdash_lang`, is set by the page script with `Path=/` and no `Domain`; with sign-in on, `qid_sso` alone has `Domain=qhome.cloud` (it holds `1`, no identity) |
| client IP from `X-Forwarded-For` | read only when the TCP peer is in `trusted_proxies` (loopback above); used only to rate-limit CSP reports |
| releases from a `vX.Y.Z` tag, `.sha256`, `.minisig` | release/README.md |
