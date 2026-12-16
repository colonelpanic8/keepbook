# Changelog

## 0.21.4 - 2026-12-16

### Changed

- Net worth and account charts default to automatic sampling, which picks
  daily, weekly, or monthly points from the selected range. Set
  `history.graph_granularity` to keep a fixed granularity.

## 0.21.3 - 2026-12-14

### Changed

- Portfolio history, asset breakdown, spending reports, and recurring detection
  run faster through cached market data and storage reads, binary-searched
  price and FX lookups, pre-indexed tag hierarchies, and bounded merchant
  clustering.
- Desktop and server views reuse the market data store and background worker
  runtime across requests, and skip computing unused balance rows on overview
  loads.

## 0.21.2 - 2026-11-10

### Fixed

- Polymarket US cash is the amount available to withdraw, so an account that
  has been emptied no longer keeps reporting its old balance.

## 0.21.1 - 2026-11-05

### Fixed

- Android status bar icons are dark on light themes instead of white on the
  light background, and follow the theme when it changes.
- Chase activity from a replaced card that shows up on its successor's feed is
  stored on the old card's account, instead of duplicating rows already there.

## 0.21.0 - 2026-10-22

### Changed

- Kalshi and Polymarket US positions are stored as contract holdings with
  their own prices instead of fixed dollar values. Prices refresh, go stale,
  and backfill history like equities and crypto, with no price source setup.
- Polymarket US NO positions appear as NO contracts, so their value and cost
  basis line up; the margin the exchange locks for them is no longer counted
  as cash. Totals are unchanged.

### Fixed

- Kalshi NO positions no longer take the YES side's outcome label.

Older app versions cannot read the new position format; update every device
that reads the same data.

## 0.20.0 - 2026-10-22

### Added

- Kalshi and Polymarket US connections sync cash balances and open prediction
  market positions, including their current values and available cost basis.
- Kalshi supports Ed25519 and RSA API keys. Both integrations support encrypted
  credentials for use across desktop and mobile devices.

Position values refresh with connection syncs; a prices-only refresh does not
update them.

## 0.19.0 - 2026-10-20

### Changed

- Accounts starts with one summary card for net worth, account count, and
  connection count, followed by a card for each connection.
- Connection status and refresh controls now live beside their accounts;
  the separate Connections tab is removed. Full-history refresh options
  remain available per connection and in the app header's refresh menu.
- On phones, accounts use compact rows within each connection card, with
  balances and inclusion controls aligned on the right.

## 0.18.0 - 2026-10-20

### Changed

- Refresh moved from the Accounts page into the app header, so it is
  available from every view. Its main action refreshes stale balances and
  then stale prices. The menu beside it offers "Refresh all prices",
  "Resync data", and "Git sync". On phones the header shows the logo without
  the app name to make room.

## 0.17.2 - 2026-10-19

### Fixed

- Net worth and stacked history charts now space points by elapsed calendar
  days, so gaps in history stay proportional to time. Hover regions and drag
  selections follow the same date scale.

## 0.17.1 - 2026-10-18

### Fixed

- On Android, folding or unfolding a foldable, switching between its inner
  and outer screens, or resizing the app in split screen no longer leaves a
  blank screen.

## 0.17.0 - 2026-10-18

### Changed

- On phones and tablets the Assets page lists each holding in one or two
  lines instead of a card: name and kind on the left, value and
  "amount × price" on the right, and the 1D/1W/1M/1Y changes in a strip
  beneath. Expanding a row adds only freshness dates and per-account
  holdings, so amount and price no longer appear twice.
- Asset quantities show two decimals, with up to eight for small amounts
  that would otherwise round to zero.

## 0.16.0 - 2026-10-09

### Changed

- Progress and results now show on the button that started the work instead
  of a floating message in the corner: "Refreshing…", then "Prices
  refreshed", returning to normal after a few seconds. Buttons keep their
  size while their state changes. Settings that save themselves and inline
  edits report on one line in their panel's header.
- Failures stay until you deal with them: the button stays red and a notice
  beneath it gives the full error, naming what failed, until you dismiss it
  or try again.
- Git sync moved into the Accounts refresh menu alongside "Refresh stale
  prices" and "Resync data".

## 0.15.0 - 2026-10-09

### Changed

- Refreshing, syncing, and saving no longer move the page. Progress and
  results appear in a floating stack at the bottom-right (along the bottom on
  phones) instead of being inserted above the content, and results clear
  themselves after a few seconds or with their close button.
- Reloading data after a sync or when switching views shows a small spinner
  on the logo instead of a "Refreshing app data…" banner that pushed the page
  down.
- The net worth, breakdown, and spending views no longer show a "Waiting on
  backend…" line above their controls while they first load; the chart
  placeholder already holds that space.

## 0.14.0 - 2026-10-09

### Changed

- A refreshed look: the sidebar shows an icon beside each view, panel
  titles and headline numbers are larger, metric labels sit above their
  values as small capitals, and panels have more room and softer corners.
- Numbers use fixed-width digits, so money and dates line up in columns.
- Chart axis labels stay near 12px at every width instead of growing on
  desktop and shrinking to near-unreadable on phones, and the net worth chart
  fills with a fade under the line.

## 0.13.1 - 2026-10-08

### Changed

- Refreshing prices always pulls remote changes into the data repository
  first, from the CLI, the sync daemon, and the app, regardless of
  `git.pull_before_edit`. A pull conflict or uncommitted changes in the data
  repository stop the refresh instead of running it on stale data.

## 0.13.0 - 2026-10-08

### Added

- Themes: alongside Fern, Settings offers Catppuccin (Latte and Mocha),
  Solarized, and Dynamic, each in light, dark, or system mode, which follows
  the OS setting. Dynamic generates a Material You palette from a seed color;
  on Android 12 and later it follows the wallpaper. Without a saved choice the
  app now follows the system's light or dark setting.
- The app bundles the Inter font, so text looks the same on every platform.

### Changed

- The Accounts view puts Git sync and price refresh in a page toolbar. Less
  common refresh options, "Refresh stale prices" and "Resync data", sit behind
  the refresh button's menu.
- Buttons, panels, badges, empty states, and switches share one consistent
  look, and switches now match the size of the segmented controls.

## 0.12.5 - 2026-10-03

### Fixed

- Schwab syncs send the `Schwab-Client-AppId` header that Schwab's
  transaction-history API now requires, fixing `400 Bad Request` failures
  when fetching transactions.

## 0.12.4 - 2026-09-27

### Fixed

- Chase card purchases at foreign merchants now record the USD settlement
  amount as USD while retaining Chase's merchant currency and any original
  amount fields in transaction metadata. A full Chase transaction sync updates
  existing records without creating duplicate transaction IDs.
- Schwab browser login now waits up to 15 minutes for MFA, tolerates missing
  capture values while waiting, and avoids redirects during MFA.

## 0.12.3 - 2026-09-14

### Fixed

- Refreshing prices on Android failed with "Auto-commit failed: lock() not
  supported". The Git auto-commit path locked a file through the same standard
  library call that 0.12.2 replaced in storage; both now share one Android-aware
  helper.

## 0.12.2 - 2026-09-14

### Fixed

- The Android app failed to load, reporting "lock_shared() not supported" for
  every stored file. Rust's standard library does not implement file locking on
  Android, so storage now calls `flock(2)` directly there.

## 0.12.1 - 2026-09-14

### Changed

- Internal only: no user-visible changes. `src/app/portfolio.rs` and
  `crates/keepbook-server/src/lib.rs` were each split into modules along their
  existing seams, and the Dioxus charts, spending view, logic, and wire DTOs
  were split into submodules. CLI commands, JSON output, storage format, and
  every public Rust path are unchanged.

## 0.12.0 - 2026-09-14

### Added

- `portfolio snapshot` and `portfolio assets` report the assets left out of a
  total and why (`valuation_issues` and `value_issue`), so a failed price
  lookup no longer looks like a holding nobody has priced. The fields are
  omitted when everything was valued.
- `sync` output reports `balances_unavailable` and `accounts_partial` when a
  provider could not return an account's holdings or a complete account list.
- `list transactions` marks each transaction with `ignored_from_spending` and
  the reason, so clients no longer re-derive the spending ignore rules.
- `list connections` and `portfolio assets` carry account and asset counts
  (`active_account_count`, `excluded_account_count`, `asset_count`,
  `liability_count`).
- `list recurring-transactions` carries `candidate_key` and `review_status`,
  and gains `--include-dismissed`.
- `portfolio history` can append a current point valued at request time, which
  the app's charts use instead of computing a range change themselves.
- Stacked portfolio history can append the same current point and a range
  summary, so the app's Net Worth Breakdown chart reads its current total and
  range change from the API.
- The overview API reports `account_totals`: the counts `list connections`
  gives per connection, summed across every connection and extended with the
  portfolio's virtual accounts, which the app's accounts page shows instead of
  counting accounts itself.

### Changed

- `list recurring-transactions` hides dismissed candidates by default, matching
  the app; pass `--include-dismissed` for the previous output.
- Intraday history points are valued at their own instant: a morning point no
  longer includes an afternoon balance change, and a same-day price recorded
  by that instant is preferred over one recorded later. Daily and coarser
  points keep their end-of-day values.
- An empty balance list from a provider is recorded as a genuinely empty
  account, while a failed balance request leaves stored history untouched
  instead of being skipped silently.
- Chase deposit accounts, which have no balance endpoint yet, say so in `sync`
  output instead of reporting a provider failure.
- Portfolio history loads accounts, balances, and prices once per request
  rather than once per point, and only collects change points inside the
  requested window.
- The app's spending, accounts, assets, recurring, and chart pages take their
  totals, counts, and formatted amounts from the keepbook API instead of
  recomputing them, so figures match the CLI exactly. Recurring amounts in
  particular round the way the CLI does rather than the way binary floats do.
- The spending over-time panel keeps its height when it has no data.

### Fixed

- Sync checkpoints are saved only after balances and transactions are written,
  so a failed write can be retried from the previous cursor.
- Concurrent writers no longer lose market-data observations; file persistence
  is coordinated across processes.
- Balances recorded in the last fraction of a second of a day are included in
  that day's valuation.
- Stored market-data observations are selected consistently by newest
  timestamp, and asset identifiers can no longer escape the price directory.
- Building the library without default features works again; every feature
  now declares the modules it uses.
- The app's spending page no longer labels a tag literally named `Untagged` the
  same as the untagged bucket, which made the two rows indistinguishable and
  made selecting either one focus the same bucket.

## 0.11.0 - 2026-08-17

### Added

- Added a declarative repository manifest in `~/.config/keepbook/app.toml` and
  `keepbook repositories setup`, which safely clones missing data repositories
  and validates existing checkouts without changing them.
- Added device-local repository state in `device.toml`, including active
  repository selection and repositories created through Settings.

### Changed

- Repository management now merges manifest-managed and device-local entries.
  Managed entries are identified in Settings and cannot be removed there.
- Repository setup reports every result as JSON and fails only after attempting
  all declared repositories.

## 0.10.13 - 2026-08-07

### Changed

- Restored the app name to "Keepbook".

## 0.10.12 - 2026-08-07

### Changed

- Renamed the app to "keepbook drop diodes" across its desktop, mobile,
  and web surfaces.

## 0.10.11 - 2026-08-06

### Fixed

- The Settings page no longer runs off the right edge on narrow phones.
  The config paths shown in each panel were widening their panel past the
  screen instead of wrapping, pushing the switches, the theme buttons,
  and the panel headings out of view. Long paths now wrap, and rows whose
  control is a dropdown or a set of options stack so that both the label
  and the control get the full width.
- The Android launcher now shows the app as "Keepbook" rather than
  "KeepbookDioxus".

### Changed

- The theme picker in Settings is now a segmented control, matching the
  other groups of mutually exclusive options in the app.

## 0.10.10 - 2026-08-06

### Fixed

- Pushing to an SSH remote no longer falls back to the git credential
  helper, which reported the confusing "failed to acquire
  username/password from local configuration" error even though SSH
  remotes never use a password. The username-only credential round that
  libgit2 performs first for SSH remotes is now answered (defaulting to
  `git`), and when no key works the error names the keys that were tried
  and points at the SSH agent.

## 0.10.9 - 2026-08-06

### Fixed

- The SSH key picked in Git Authentication is now saved once a sync
  succeeds, instead of living only for the lifetime of the running app.
  On Android, where there is no `~/.ssh` to fall back to, the key was
  lost whenever the system reclaimed the app and the next sync failed
  with "SSH private key is empty and no saved SSH key path is
  configured".

## 0.10.8 - 2026-08-05

### Changed

- The navigation drawer now animates instead of appearing and vanishing
  instantly: the panel slides in from the left while the scrim fades.
  Closing plays the same transition in reverse. Systems configured to
  reduce motion keep the previous instant behaviour.

## 0.10.7 - 2026-07-25

### Fixed

- Date fields now dismiss the native calendar once a date is picked,
  instead of leaving it open over the chart or transaction row it was
  opened from. Applies to the spending custom range, both history
  charts, and the transaction reporting date. Keyboard entry is
  unaffected.
- Dropdowns keep the theme's surface colour in dark mode instead of
  falling back to a light platform background, which the repository
  switcher made most visible. Both themes also declare their colour
  scheme, so select popups, date-picker calendars, and scrollbars follow
  the active theme.

## 0.10.6 - 2026-07-25

### Fixed

- Regenerated the fastlane changelog for 0.10.5 with
  `scripts/fdroid/changelogs.py` instead of hand-writing it; the mismatch
  failed CI's "fastlane changelogs are current" check.

## 0.10.5 - 2026-07-25

### Changed

- Replaced the wrapping option rows for spending Range, View, and Bucket
  (and the net worth graph's Range and Sampling) with a segmented-control
  pattern that lays options out as a single row of equal-width columns,
  so an option can no longer spill onto its own line on narrow screens.
  Segments now size their type and padding from the space actually
  available to them rather than the viewport.
- Collapsed the spending view's custom start/end date pickers behind a
  single disclosure row that reads as "start → end" until expanded.
- Replaced the always-visible, usually-disabled "All" button with a
  contextual chip that only appears while a tag or period is focused.

## 0.10.4 - 2026-07-25

### Fixed

- Matched the mobile workspace's top padding to its side and bottom margins;
  it was previously half their size, leaving the gap under the header
  noticeably smaller than the gaps elsewhere.

## 0.10.3 - 2026-07-25

### Fixed

- Removed a double-counted safe-area gap below the sticky mobile header,
  which left an oversized empty space above the first card on phones with a
  status bar or notch inset.

## 0.10.2 - 2026-07-24

### Changed

- Grouped the price-updated timestamp with the other freshness timestamps
  (amount checked, amount changed) in the Assets view, placed first among
  them.

## 0.10.1 - 2026-07-24

### Fixed

- Cut the Android release APK from 76 MB to 28 MB by stripping symbols and
  enabling whole-program optimization, bringing it under the size limit for
  third-party F-Droid repositories such as IzzyOnDroid.

### Added

- Published a self-hosted F-Droid repository, rebuilt automatically from each
  release's signed APKs.

## 0.10.0 - 2026-07-24

### Changed

- Integrated the active repository selector into the compact navigation header
  while retaining the labeled, full-width selector in the wide sidebar.
- Kept the compact header completely stable when opening navigation, attaching
  the menu drawer beneath it without moving or resizing the hamburger,
  repository selector, logo, or title.

### Fixed

- Kept navigation visible while scrolling across compact desktop and mobile
  layouts.
- Removed the redundant repository-switch success message after switching.

## 0.9.2 - 2026-07-23

### Fixed

- Reworked the phone Assets view into compact list rows with a single summary
  card, one-line sorting, and freshness/account details available on expansion.
- Moved amount-check and amount-change timestamps to the end of the Assets view
  and reduced their visual priority across desktop and mobile layouts.

## 0.9.1 - 2026-07-21

### Fixed

- Redesigned the Assets view at mobile widths as compact, labeled cards that
  foreground each holding's value and clearly group position, performance, and
  freshness details without horizontal scrolling.
- Restored access to every Assets sort on mobile with dedicated field and
  direction controls, including amount/price freshness and all trailing-change
  periods.

## 0.9.0 - 2026-07-20

### Added

- Added sortable price-update, amount-check, and amount-change timestamps to
  every row in the Assets view.
- Added Assets view controls for switching trailing changes between percentage
  and absolute values and for optionally including holding amount changes.

### Changed

- Asset trailing changes now isolate price movement by default, valuing the
  current amount at both current and historical prices.

## 0.8.1 - 2026-07-18

### Added

- Added configurable desktop window decorations with `auto`, `system`, and
  `hidden` modes. Auto mode keeps the frameless window on Hyprland and uses
  native system decorations elsewhere.

## 0.8.0 - 2026-07-17

### Added

- Added an XDG application registry for managing multiple Keepbook data
  repositories, including repository creation, cloning, switching, syncing, and
  removal from the Dioxus app.
- Added portfolio asset and liability breakdowns to the CLI, API, and Dioxus
  app.

### Changed

- Added a device-level environment override for starting the desktop app
  minimized to the system tray.

## 0.7.5 - 2026-07-17

### Fixed

- Restored persisted Android SSH private keys from app-private storage even
  when no device-config path is available, without probing desktop home keys.
- Fixed CI failures from new Rust 1.97 Clippy lints and Android builds exhausting
  hosted-runner disk space.

## 0.7.4 - 2026-07-15

### Fixed

- Kept net-worth and account charts aligned with the current portfolio snapshot
  when history contains a UTC date that is tomorrow in the local timezone.
- Refreshed account and net-worth data when navigating back to those views or
  reopening the desktop app from the system tray.
- Moved the Git SSH identity path out of repository `keepbook.toml` files and
  into device-local configuration. Saving Git settings now also removes legacy
  `ssh_key_path` entries from the repository config.
- Fixed desktop Git SSH pushes when an available SSH agent has no usable
  identities. Git authentication now tries configured and default private keys
  before the agent and advances to the next credential after a rejected key.
- Moved the Git sync action to the end of the Accounts view controls.

## 0.7.3 - 2026-07-12

### Fixed

- Made spending-chart tooltips expand to fit their longest line and reposition
  within the chart so text remains inside the tooltip at either edge.

## 0.7.2 - 2026-07-12

### Fixed

- Split multi-tagged transaction amounts across distinct categories at currency
  precision, keeping spending breakdowns additive to their period totals.
- Updated spending-chart segment tooltips to show both the hovered category
  amount and the total for its time bucket.

### Changed

- Kept loaded UI content available during background operations while showing
  nearby progress, success, and failure status.

## 0.7.1 - 2026-07-12

### Fixed

- Replaced bright spending-chart dividers with subtle dark-theme separators.
- Removed stacked-area outlines that rendered as vertical artifacts in the net
  worth breakdown chart.

### Changed

- Renamed the misleading Contributions view to Net Worth Breakdown.

## 0.7.0 - 2026-07-11

### Added

- Added a Settings toggle that starts the desktop app hidden in the system tray.
  The preference is saved to `[tray].start_minimized` and takes effect on the
  next launch.

## 0.6.0 - 2026-07-10

### Added

- Added recurring-cost estimates for the fitted interval, typical charge, and
  annualized cost to the recurring transaction API and Dioxus app.
- Added annual-cost and confidence sorting to the Dioxus recurring-cost view,
  with highest annual cost shown first by default.
- Made the Dioxus web API origin configurable at build time with
  `KEEPBOOK_API_BASE` for remote and Tailscale previews.

### Changed

- Reworked recurring-cost detection to keep only active outflows with stable
  amounts and predictable weekly-through-yearly schedules. Irregular purchases,
  income, expired patterns, and two-occurrence coincidences are excluded.
- Recurring estimates now use only the latest uninterrupted schedule run so
  stale price history does not distort the current cost projection.
- Redesigned recurring cards to foreground interval, per-charge cost, observed
  range, annual cost, next expected date, and supporting transactions.

## 0.5.10 - 2026-07-07

### Fixed

- Fixed Android/mobile Git SSH auth during auto-push by loading configured and
  default private key files into memory before creating libgit2 credentials.
  This avoids libssh2 private-key path handling failures during price refresh
  auto-commit pushes.

## 0.5.9 - 2026-07-07

### Fixed

- Fixed mobile Git auto-commit pushes after price refresh when `[git].ssh_key_path`
  points at a stale or desktop-only private key path. Git credential setup now
  ignores missing key files and falls back to the app-private
  `keepbook_sync_key` identity.

## 0.5.8 - 2026-07-07

### Added

- Clicking a segment of a bar in the spending view now focuses that category
  within that period: the transaction list and totals are limited to the
  selected category and time bucket. A "Focused" chip (and re-clicking the same
  segment) clears the focus.

## 0.5.7 - 2026-07-07

### Fixed

- The net worth chart's last data point now matches the total on the accounts
  page. History requests no longer send a local-timezone end date, which had
  trimmed freshly synced points stamped with the next day's UTC date off the
  end of the chart.

### Added

- Added a "Resync data" action to the accounts view that reloads all data from
  disk (via a new `POST /api/reload` endpoint / native reload) without
  restarting the app.
- Charts now refetch whenever data is refreshed (pull-to-refresh, price
  refresh, or tray sync), so graphs no longer show stale pre-refresh data.
- The CLI honors `KEEPBOOK_DISABLE_AUTO_COMMIT` to suppress git auto-commit
  even when it is enabled in config.

## 0.5.6 - 2026-07-06

### Changed

- Show the keepbook logo next to the title in the Dioxus app's navigation
  header so the brand mark is visible in-app.
- Reduced the Android adaptive launcher icon's foreground from 66% to 55% of
  the canvas so it no longer feels oversized inside launcher masks.

## 0.5.5 - 2026-07-06

### Fixed

- Made selected text (such as prices-sync error messages) copyable in the
  Dioxus desktop app. Release builds suppressed the WebKit context menu, so
  text could be highlighted but the "Copy" option never appeared; the native
  menu is now restored whenever there is an active text selection or editable
  field.

## 0.5.4 - 2026-07-05

### Fixed

- Fixed Android Git push operations failing with libgit2 certificate error -17
  by accepting host certificate callbacks in the Android Git path.

## 0.5.3 - 2026-07-04

### Changed

- Reduced the generated Android launcher icon scale so the adaptive icon uses
  the standard safe-zone size and the legacy square icon has more padding.

## 0.5.2 - 2026-07-02

### Added

- Made the category subsections of the spending "Over Time" bar chart clickable
  in the Dioxus app. Clicking a segment pins the tooltip to show that single
  category's amount and transaction count for that period; clicking it again
  restores the period totals.

### Changed

- Reworked the generated Android launcher icon as an adaptive icon so the logo
  fills more of the masked tile (appears larger) and rendered its background
  with the Keepbook accent green (`#638A68`).

## 0.5.1 - 2026-07-02

### Changed

- Made generated Android launcher icons slightly larger and rendered their
  background with the Keepbook foreground green.

## 0.5.0 - 2026-06-23

### Changed

- Released the current Keepbook application line as minor version 0.5.0.

## 0.4.19 - 2026-06-19

### Changed

- Rendered Android launcher icons on a black background with slightly larger
  Keepbook artwork.

## 0.4.18 - 2026-06-19

### Fixed

- Pointed Android Git SSH known-hosts lookup at app-private storage so mobile
  Git sync can initialize libgit2 without a conventional user home directory.

## 0.4.17 - 2026-06-18

### Added

- Added application version and git commit metadata to the Dioxus settings view.

## 0.4.16 - 2026-06-18

### Fixed

- Made `[git].ssh_key_path` the canonical SSH identity for all libgit2 fetch,
  pull, push, and auto-push operations.
- Updated Dioxus Git settings to persist selected SSH keys into the shared git
  configuration instead of a Git Sync-only path.

## 0.4.15 - 2026-06-15

### Added

- Added exact and close string-match spending rankings to the Dioxus spending view, backed by headless spending report grouping.

## 0.4.14 - 2026-06-13

### Fixed

- Set the Linux desktop window class before GTK initialization so taskbars can match the Keepbook icon.

## 0.4.13 - 2026-06-13

### Fixed

- Added app-id desktop metadata and icon aliases to Dioxus Linux release bundles.

## 0.4.12 - 2026-06-12

### Fixed

- Wrapped Linux keepbook package executables with the OpenSSL runtime library path.

## 0.4.11 - 2026-06-12

### Fixed

- Fixed the Nix flake package version and OpenSSL inputs for clean keepbook builds from downstream flakes.
- Simplified Marketstack single-date close fetching to avoid a Rust 1.95 release-build compiler ICE.

## 0.4.10 - 2026-06-12

### Added

- Added transaction effective dates for assigning transactions to a reporting date without changing the synced transaction date.
- Added Dioxus spending UI controls for saving and clearing transaction effective dates.

## 0.4.4 - 2026-05-24

### Fixed

- Set the Dioxus desktop window and launcher icon identity consistently on Linux.

## 0.4.3 - 2026-05-23

### Fixed

- Enlarged the Keepbook launcher artwork on mobile by removing excess transparent icon padding.

## 0.4.2 - 2026-05-23

### Fixed

- Corrected Android Git clone paths that retained stale macOS Application Support locations.
- Made the Android Git Sync clone location editable in settings.
- Packaged the keepbook launcher icon in Android release builds.

## 0.4.1 - 2026-05-22

### Fixed

- Constrained the Dioxus desktop workspace and spending layout so fullscreen ultrawide windows do not over-expand the UI.

## 0.4.0 - 2026-05-15

### Added

- Added a spending-over-time chart in the Dioxus UI.
- Added manual value assets so non-priced holdings can be included in portfolio valuation.
- Added stacked net worth charts and tooltips for drilling into portfolio composition.
- Added a recurring transaction review UI backed by persisted recurring review state.
- Added recursive tag hierarchy configuration for aliases, parent tags, and rollups.

### Changed

- Replaced legacy transaction categories with tag and subtag based classification.
- Updated spending, transaction rule, batch tagging, TUI, and AI rule flows to use the tag model consistently.
- Improved portfolio, spending, and balance outputs so tag hierarchy and manual value assets are reflected in derived reports.

### Fixed

- Kept host-local Git SSH key paths out of shared `keepbook.toml`.
- Prevented automated data commits from staging `keepbook.toml`, so local machine settings are not pushed with portfolio or sync snapshots.
