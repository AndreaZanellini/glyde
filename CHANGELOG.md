# Changelog

All notable changes to Glyde are documented here.

This file is written for the **maintainer and users, not for developers**: describe
what changes for someone using the app, in plain language. It is the primary way the
maintainer reviews work without reading code. Every PR adds a line here.

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Versioning: [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-11-22

### v0.1.0 in short
The first public release. What Glyde does, in one place; the detailed
history of every change follows below this summary.
- **Open a measurement file and see it at once**: CSV, TSV and TXT with any
  delimiter, decimal separator and common encoding, and Parquet files or folders
  of Parquet files. Files larger than memory open too, the first part of the
  plot appearing while the rest is read, and Glyde never uses more than
  `min(25 % of RAM, 4 GB)`.
- **Glyde says what it guessed**: the Inference line under the file name shows the encoding,
  delimiter, decimal separator, time column, time format, time zone, sampling
  rate and gaps, marks anything uncertain, and offers a one-click correction.
- **Three views on one time axis**: one plot per numeric channel (or all on one
  plot), compact tracks for on/off flags, states and events, and a Welch
  spectrum computed on the raw samples of what you are looking at. Gaps look
  like gaps and can be compressed; two cursors measure Δt, ΔY and slope.
- **A new look**, light or dark as your system is set, and an app icon.
- **Known limitations** are listed in the README and on the release page:
  speed on very large files is below Glyde's own targets, outliers are not
  flagged yet (v0.2), and a few input corners are open issues.

### Release
- **On Windows, Glyde no longer opens a black console window next to its own
  window.** The release dry run showed that `glyde.exe` was built as a console
  program, so every double-click opened an empty console window as well. It is
  now built as a window app, in the portable `.exe` and in the installed one.
  The log keeps working as before: the daily log file is unchanged, and when
  you start Glyde from a terminal, its log lines still show in that terminal
  (SPEC §6 asks for both). One difference from a console program: the terminal
  gives you its prompt back right away, and the log lines appear after it. The
  first log line says where they go (`console=ParentTerminal` from a terminal,
  `console=FileOnly` from a double-click). A test reads `glyde.exe` on the
  Windows CI and fails if it is a console program again.
  **To check:** on Windows, double-click the next dry run's portable `.exe`:
  only Glyde's window opens.
- **Every download now carries the licenses of the open-source code inside
  Glyde.** Glyde is built on 380-odd open-source libraries and three fonts.
  Their licenses (MIT, BSD, Apache-2.0, the font licenses and a few more) ask
  that their copyright and license text come with every copy of the app. Until
  now only Glyde's own license was in some of the packages. A new file,
  `THIRD-PARTY-LICENSES.txt`, lists every library and font with the license
  it is used under, followed by the full text. It is now in every package:
  - inside the Mac app, next to `LICENSE` and `NOTICE` (in
    `Glyde.app/Contents/Resources`);
  - in the Windows installer's folder;
  - in the Linux AppImage and tarball;
  - and, for the portable Windows `.exe`, on the release page as
    `glyde-<version>-third-party-licenses.txt`.

  The README links it. The file is generated from `Cargo.lock` with
  `cargo-about` (`packaging/third-party/generate.sh`). A test fails when a
  dependency update leaves it out of date, and says how to regenerate it.
  **To check:** the next release dry run's artifacts contain the file in each
  package; open it in a text editor.
  - Two license texts in it have no copyright line ("Copyright (c) <year>
    <copyright holders>"). Those crates (the `objc2`/`block2` family for macOS,
    and `wayland-protocols-plasma`) ship no license file of their own, so the
    standard MIT text stands in, as it does on crates.io.
- **The v0.1.0 release page and this section are prepared (issue #11).** The
  CHANGELOG now has this `[0.1.0]` section and an `[Unreleased]` one above it
  for what comes after the release. The release page that GitHub
  shows on download now lists the **known limitations** of v0.1 in plain
  language, the same list as the README, after the steps for opening an
  unsigned build. A test checks that every limitation the README names, by issue
  number, is on the release page too, and that the version in `Cargo.toml` has
  a dated section here.
  **To check:** once v0.1.0 is tagged, the GitHub Release page shows the
  unsigned-build steps, then the known limitations.
  - **Still to do before the tag:** the CI hardening patch that only you can
    apply, a new release dry run after it, and the 10-file smoke ritual.
  - **Assumptions to veto:** the `[0.1.0]` section is dated 2026-11-22, the
    day this was prepared; it must be set to the day you tag.

### Documentation
- **The README's License section says plainly what the license allows:**
  anyone may use, change and redistribute Glyde, and the license includes an
  explicit patent grant.
  **To check:** the README's License section, at the bottom.
- **A README and a user guide written for you, not for developers.** The README now has a screenshot of the app, how to install it on each
  system (including the one-time step for this unsigned build), first steps,
  the known limitations of v0.1, where the log file is, and how to report a
  file that won't open. `docs/USER-GUIDE.md` explains, in a few pages, the
  inference bar and its corrections, moving around the time view, stacked and
  overlaid channels, state tracks, gaps and Compress, the cursors, the spectrum,
  large files, and where the log and the cache live. The screenshot is the real
  app (this release's build, Linux, 1440 × 900) on the engine test-bench showcase
  file, after Fit to data. A test checks that their
  links, the first-run steps, the log and cache folders, and every button name
  the guide prints in bold stay true to the app.
  **To check:** read the README as if you were a new user; follow it to a plot.
  - `docs/M3-CLOSEOUT.md` moved to `docs/history/`, next to the old roadmap,
    with a short note on what each archived file was. Code comments that cited
    the old roadmap's milestones now point to `docs/history/ROADMAP-M0-M9.md`.
  - **Assumptions to veto:** this summary sits at the top of `[Unreleased]`
    rather than under a `[0.1.0]` heading, because the version is not tagged
    yet; the release PR (#11) turns `[Unreleased]` into `[0.1.0]`. Moving
    `ARCHITECTURE.md` and `ROUTINES.md` under `docs/dev/` needs edits to files
    only you change, so it waits on your choice. The golden test
    files still cite the old roadmap path in their comments: they are left
    untouched on purpose.

### Security
- **`serde_json` updated from 1.0.150 to 1.0.157.** Three security advisories
  against 1.0.150 were published after the release dry run (RUSTSEC-2026-0649,
  -0650, -0659), and the license and advisory check in CI started failing on
  every change. Glyde was not exposed: it uses `serde_json` only to read back the
  small description file it writes next to its own cached copy of an opened
  file, into fixed fields, without the features the advisories are about. The
  update changes only that crate; `THIRD-PARTY-LICENSES.txt` is regenerated
  for the new version number.
- **You can check that a file you downloaded is the real one.** v0.1 is not
  signed, so each release now also publishes a `SHA256SUMS` file with every
  file's fingerprint, and a signed record, made by GitHub during the build,
  showing that each file was built by this repository's CI from the released
  source. The README and the release page explain both checks in two lines:
  `sha256sum -c SHA256SUMS --ignore-missing` (or `shasum` on macOS,
  `Get-FileHash` on Windows) and `gh attestation verify <file> --repo
  AndreaZanellini/glyde`. The release files are now built from source with
  no build cache carried over from earlier runs.
  **To check:** after the next release dry run, download one file from its
  artifacts and run `gh attestation verify` on it: it says the attestation
  verified.
  - Patch applied by hand by the maintainer, as the CI files require. Tests
    check that `release.yml` produces the checksums and the record, and
    builds the release files with no cache.
- **A security policy.** `SECURITY.md` explains how to report a security
  problem privately (the repository's Security tab → Report a
  vulnerability, also offered when someone opens a new issue), what counts as
  one, and that only the latest release gets fixes. On GitHub, secret
  scanning, Dependabot alerts and private vulnerability reporting are now on.
  **To check:** click New issue on GitHub: "Report a security vulnerability"
  is in the list.
- **The Linux AppImage no longer starts with a piece downloaded unchecked.**
  Every AppImage begins with a small program, the "runtime", which is the
  first thing that runs when you open the file. The AppImage tool used to
  download the newest one at every build, from a release that changes over
  time, without checking it (seen in the v0.1.0 dry run log). The build now
  uses the runtime of one fixed release (20251108), checks it against its
  SHA-256 fingerprint (the one GitHub shows for that file), and stops if it
  does not match. Tests run the packaging script and check that a runtime
  with the wrong fingerprint never reaches the AppImage.
  **To check:** the next release dry run builds the AppImage, and its log
  shows `runtime-x86_64: OK` and no "Downloading runtime file" line.
- **The build that makes the downloadable files is harder to tamper with.** Nothing changes in the app. Every outside GitHub Action CI
  uses is now fixed to one exact commit, so nobody can swap it later behind a
  version tag. One of them, the action that installs Rust, has no versions, so
  it is fixed to the commit its `stable` branch pointed to on 2026-11-21. The AppImage tool is checked against its known
  fingerprint before it runs. Each CI job gets only the permissions it
  needs: only the release job, the one that publishes a release, may write to
  the repository.
  **To check:** CI runs green; a release dry run still builds the files for all
  three systems.
  - Patch applied by hand by the maintainer, as the CI files require. Before
    that, the fixed versions were checked against their tags and the AppImage
    tool's fingerprint against the one GitHub shows (2026-11-26).
- **A library Glyde uses indirectly is updated to close a published advisory
  (RUSTSEC-2026-0592).** `url` goes from 2.5.8 to 2.5.9. It comes in
  through the file dialog and the window toolkit; Glyde itself never reads URLs
  from your files, so nothing changes in use. The advisory had turned the
  automatic security check red on every pull request.
- **Longer fuzzing before the release.** Each of the three fuzz
  targets ran for over 3 hours. The crashes they led to are fixed (described below). What is still open: a crafted Parquet file of about 1 KB
  can make Glyde try to reserve many gigabytes and close (#25), or keep one
  open busy for minutes. A newer patch release of the Parquet library
  (60.2.0) removes the second and part of the first; updating to it is
  proposed for you to decide. The run is recorded in
  `docs/dev/security.md`, and every crafted file it found is kept in
  `crates/glyde-core/fuzz/known/` with timings.
- **The security review before v0.1.** The full write-up is in
  `docs/dev/security.md`. What changes for you:
  - **A damaged Parquet file no longer crashes Glyde.** A fuzzer found two
    ways to crash it in its first minutes, and torture-corpus cases 64 and
    65 now keep both fixed. A file whose footer points outside the file
    shows "could not read … as Parquet: column chunk N of row group M lies
    outside the file". Damage deeper inside the data, which only the Parquet
    library itself notices, shows "could not read … as Parquet: its data is
    damaged (the Parquet reader failed on it; details are in the log)". The
    app stays open either way.
    **Assumption to veto:** to make the second message possible, the
    released app now *unwinds* on an internal error instead of stopping
    dead, and only a Parquet open is allowed to recover from one. Any other
    internal error still closes the app, as before, with one exception: an
    internal error on a background task (a spectrum, for instance) *while* a
    Parquet file is opening ends only that task, and it shows "failed". A
    test checks that an internal error outside a Parquet open still closes
    the app.
  - **A damaged reopen cache no longer crashes Glyde either.** If the cached
    copy of a file you opened before is damaged or edited, Glyde now notices,
    reads the original file again and rewrites the cache. Before, one bad
    number in the cache could close the app on reopen.
  - **One more damaged-cache crash is fixed.** The longer fuzz
    runs before the release found that a cached text column whose stored
    length points past the end of the cache file could still close the app
    on reopen, by asking for an impossibly large block of memory. Glyde now
    treats that cache as damaged too: it reads the original file again and
    rewrites the cache, and the log says "a string runs past the end of the
    file".
  - **More crashes from huge time values are fixed.** The
    longer fuzz runs and the review of their fixes found them. All came from
    time values too large, or written too long, for Glyde's internal arithmetic.
    - A CSV whose numeric index column holds astronomically large values (for
      example `-1e300` next to `1e300`) could crash Glyde while it measured the
      gaps between samples. It now opens normally.
    - A column of integers too large to be any real time stamp (beyond ±10²¹,
      far past what a 64-bit number can hold) could crash Glyde while it
      guessed the time format, or when you forced "epoch seconds" on it. Such
      a number is now simply not a time stamp. Without a forced format, the
      file opens with a numeric index. With "epoch seconds" (or milliseconds,
      LabVIEW or Excel) forced, Glyde refuses that choice and names the value:
      "… not an integer or decimal number of epoch ticks within ±10²¹".
    - An epoch, LabVIEW or Excel time stamp written with more than 38
      decimal places crashed Glyde on open. Digits past the 24th are now
      ignored: they are far below any time unit Glyde keeps.
    - A damaged reopen cache whose stored time stamps are impossibly large is
      now treated as damaged: Glyde reads the original file again, and the log
      says "a timestamp lies beyond any parsed value".
    **Assumption to veto:** a numeric index value beyond about ±8.5×10²⁸ is
    still not stored exactly, as before (the limit used to be ±1.7×10²⁹). It
    is pinned to that limit, so two such values can land on the same point
    of the time axis. No real index comes near this. Whether the app should
    *say so* when it happens is issue #27.
  - **Your cached data and logs are private to your account** on macOS and
    Linux. The cache folder and the folder holding the logs are made readable
    by you only, at startup, including folders an older Glyde already created
    (the log line says "made the directory readable by its owner only").
    Windows already keeps these folders private.
  - **The "Log file" box in bug reports** gives the right log folder for macOS
    (`~/Library/Application Support/com.glyde.Glyde/logs/`) and Windows
    (`%LOCALAPPDATA%\glyde\Glyde\data\logs\`). It also warns that the log
    contains file paths, column names and some values, so you can redact them
    before you attach it.
  - **Behind the scenes:** two yanked dependencies updated (`clipboard-win`,
    `async-executor`), and three fuzz targets added for CSV files, Parquet
    files and Glyde's own caches (`docs/dev/fuzzing.md`).
  - **Waiting on you:** a ready-to-paste CI patch (pin GitHub Actions
    by commit, check `appimagetool`'s checksum, least-privilege tokens).
    #23 and #24 ask you to decide two known limits, documented for now:
    a CSV truncated by another program *while* Glyde reads it still crashes
    on macOS and Linux, and cached values carry no checksum.
  - **Known limits found by fuzzing, not fixed here** (they sit inside the
    Parquet library; a candidate for the v0.1 release notes): a crafted
    Parquet file of about 1 KB can make Glyde use all your memory (#25), or
    make its open spin forever without being cancellable. Ordinary
    corrupted files are very unlikely to look like this.
  - **To check:** open `testdata/corpus/case-64-parquet-negative-column-chunk-offset.parquet`
    and `testdata/corpus/case-65-parquet-dictionary-page-missing.parquet`.
    Each shows an error message, and the app stays open.

### Design preview
- **A mockup of the new look, to review before anything changes in the app.** Open `docs/design/glyde-mockup.html` in a
  browser: it is an interactive page that draws the real engine test-bench
  showcase file. It proposes one time axis at the bottom shared by every
  channel, a plot per numeric channel by default, compact state lanes that
  never take more than a third of the window, a resizable spectrum panel, two
  measurement cursors with a readout panel, and a new palette and fonts in
  light and dark. The app itself is unchanged. **What to review** (top right of
  the page) lists the 13 decisions it asks you to make. It also reserves the row of the
  anomaly gutter (outliers arrive in v0.2), which today marks missing samples. You can also
  **drop your own CSV, TXT or Parquet file on the page** to see it in the
  new layout. It is read in the browser only, never uploaded, by a
  simplified reader that shows everything it guessed. **Assumptions to
  veto:** at most 8 numeric channels on screen at once (one per color), the
  first 8 in file order shown on open; state lanes capped at 32 % of the time
  view; Inter and JetBrains Mono embedded in the app.

### Added
- **Glyde has an icon.** The wave from the approved mockup's
  toolbar mark, blue fading to petrol, on a dark graphite tile, in the colors
  of the new look. You picked it from eight drawn options. You see it in
  the window's title bar, the taskbar and the app switcher on all three systems,
  in the macOS Dock and Finder (`Glyde.app`), on `glyde.exe`, its installer, its
  Start-menu and desktop shortcuts and in Windows' "Apps & features", and in the
  Linux AppImage. **To check:** download the release dry-run artifacts, install
  or open each one, and look at the Dock / taskbar. **Known limit:** on a dark
  desktop or a dark Dock the graphite tile's edge is faint, so the wave carries
  the icon there. To change the drawing later, one source file
  (`packaging/icon/glyde.svg`) and one command regenerate every size.
- **Measurement cursors A and B on the time view.** Press
  **Cursors** in the time view's toolbar: two vertical lines, A and B, appear
  at a third and two thirds of what you are looking at, across every numeric
  plot and state lane down to the time axis. Drag a line to move it; it jumps
  to the nearest sample. A panel on the right reads:
  - the timestamp of the sample under A and under B;
  - **Δt = B − A**, exact (picoseconds stay picoseconds, `case-41` reads
    `5 ps` from its first to its last row), and **1/Δt** in Hz;
  - for every numeric channel you show: its value at A and at B, exactly as
    in the file, **ΔY = B − A** and the slope **ΔY/Δt** per second.

  Every value is read from the file's own sample under the cursor, never
  from the drawn overview. A missing sample (NaN) reads `missing`, with no
  ΔY or slope: nothing is interpolated. On a compressed axis Δt is still the
  real time between the two samples. Press **Cursors** again to remove them;
  opening another file (or correcting this one) removes them too.
  **To try it:** place A and B on a ramp and compare Δt, ΔY and the slope with
  a hand calculation.

  **Assumptions to veto:**
  - ΔY of a decimal column is rounded to the most decimals either value is
    written with, so `10.4 − 10.1` reads `+0.3`, not the computer's
    `0.3000000000000007`. Whole-number columns differ exactly, even beyond
    2⁵³ (`case-50` reads `+1`).
  - Slopes and 1/Δt show 6 significant digits; Δt is never rounded.
  - On a file whose time column is a plain index (no unit), the panel says
    **Δx** instead of Δt and the slope has no "/s". Δx is never rounded
    either: rows `0` and `1234567` read `1234567`.
  - A cursor is grabbed only on the numeric plots (within 6 px of its line),
    not on the state lanes, where a drag still pans.
  - Not in this change: the per-channel unit next to ΔY (issue #13, v0.2)
    and the optional horizontal cursors for a pure vertical distance (SPEC
    §4.1; the approved mockup left them for later).

### Changed
- **Zooming and panning move along time only, and the y axis follows what you
  see.** Before, Ctrl/⌘ + wheel zoomed both axes, so a few steps
  into `01_engine_testbench.csv` left an empty plot; after a pan the y range
  stayed put and a signal that changed level left the screen; and zoom-out went
  on until the whole file was a dot. Now:
  - **The wheel, a pinch and a drag act on time only**, on every plot and state
    lane alike.
  - **Each plot's y range frames the values it is showing**, with a little room
    above and below, and moves with them as you pan and zoom. A flat stretch is
    shown around its value, not squashed onto a line.
  - **A box-zoom (drag with the right mouse button) still zooms y too**, and that
    plot's y then stays where you put it while you pan, until **Fit to data**, a
    double-click on that plot, or switching Stacked/Overlaid hands it back to the
    data. A right-button drag that does not zoom (no height) changes nothing.
  - **Zoom-out stops at the whole file plus 5 % either side; zoom-in stops at one
    typical sample interval** (two samples across the plot; for a file whose time
    column mostly runs backwards, the average interval). **A pan never takes the
    view off the data**: the middle of the view stays on the file.
  - **Fit to data now leaves the same 5 % room above and below** as the first
    view of a file and the y that follows the view, so the highest and lowest
    samples are never cut by the plot's frame.

  **Assumptions to veto** (SPEC §4.1 says "pan, zoom (wheel/pinch, box-select),
  fit-to-data" and nothing about y): y follows the view, a box-zoom pins y, the
  deepest zoom is one median sample interval, and there is no separate y-zoom
  gesture (such as Shift + wheel). **Try it:** open `01_engine_testbench.csv`,
  Ctrl/⌘ + wheel into 09:16 → every signal stays framed; drag left and right →
  y follows; zoom all the way out → the file fills the plot and stops there.

- **Time reads as dates and times, everywhere.** Before, a file
  timed in epoch seconds/ms/µs/ns, LabVIEW or Excel serial days showed raw
  numbers (`1782036250587450`, `46023.86`) on the time axis and in the cursor
  readout, and every file got a floating `x = 1773306959.64` label on top of
  the data. Now:
  - **The time axis shows times of day** (`10:10`, `10:20` … or `10:04:10.588`
    when zoomed in deep), with the **date written once**, under the first label,
    and again only where the day changes. A span of days shows dates, months
    `2026-03`, years `2026`. A `DD/MM/YYYY` or `MM/DD/YYYY` file keeps its own
    date order.
  - **The zone is always named** under the first label: `UTC` for epoch and
    LabVIEW files, `UTC+02:00` when the file carries an offset (the axis then
    reads that wall clock), `naive local time` when it carries none (SPEC §2.1:
    never an invented zone).
  - **6–10 labels across a full-width window**, fewer as it narrows, never
    overlapping, and **none cut at the left or right edge**. The plots' vertical
    grid lines sit exactly over the labels.
  - **No more `x = …` tooltip** over the data. The crosshair stays; the readout
    row under the plots is where you read the exact time and values.
  - **The cursor readout** shows a numeric timestamp as a date with its raw value
    beside it, e.g. `2026-06-21 10:04:10.587450 UTC (1782036250587450)`. Text
    timestamps read exactly as the file wrote them, as before.
  - On a **compressed axis**, each stretch between gaps is labelled on its own
    real times, and each collapsed gap shows `⫽`.

  **Try it:** open `02_pv_inverter_spill.csv` and `01_engine_testbench.csv` in a
  1440×900 window; zoom from the whole file down to milliseconds; open the epoch,
  Excel and LabVIEW corpus cases (`case-29` … `case-34`).
  **Assumptions to veto:** an Excel serial date is naive local time (it carries
  no zone), as the inference bar already says; the readout keeps the raw value in
  brackets after the readable time; dates on the axis are ISO (`2026-03-12`)
  except for day-first/month-first files. Sub-microsecond precision on the plot
  itself (case-41's picosecond file) is still open, next on the roadmap.

- **Each numeric channel gets its own plot by default.** Before, every
  numeric channel shared one plot and one y axis, so a large channel (a cycle
  counter in the thousands, engine speed in rpm) flattened every small one (lambda
  ≈ 1, a 12 V battery) into a line at zero. Now the time view stacks one plot per
  shown channel, one under the other, each with its own y scale, all on the one
  time axis at the bottom. What you will see:
  - **Stacked / Overlaid buttons** next to "Fit to data", like the spectrum panel's.
    Stacked is the default (the approved mockup); Overlaid puts every shown channel
    back on one plot with one y axis. Switching frames each plot's y on its
    channels and keeps the time span you were looking at.
  - **Every stacked plot is named** at the top of the column on its left, after a
    short bar in its color, so a channel is never told by its color alone.
  - **Pan, zoom, "Fit to data", Compress and a click next to a gap act on every
    plot at once**: they share one time axis. "Fit to data" frames each plot on its
    own channel. Dragging a plot up or down still moves only that plot's y.
  - **The readout under the plots** lists every shown channel's value at the
    pointer, whichever plot you hover.
  - Hiding a channel in the channel list removes its plot; the others share the room.

  Checked by tests (one plot per channel, each on its own scale; a drag on one plot
  pans them all; Fit, Compress, hover and the Overlaid toggle) and by the frame-time
  benchmark with 32 stacked channels (numbers in the pull request). **Assumptions to
  veto:** the plots split the height equally however many channels are shown, so with
  dozens of channels each plot gets thin, and with a couple of hundred each is a
  one-point sliver (they always stay inside the window, with the readout and the time
  axis under them; use Overlaid or hide channels): the mockup's limit of 8 channels
  on screen is not built yet (issue #19). The y range of a stacked plot does not follow the
  visible data yet when you zoom in time: that is the next roadmap item.
  Switching layout re-fits each plot's y to its channels, forgetting a y zoom.
- **The time view is laid out as tracks with one time axis at the bottom, and
  the spectrum gets real room.** This is the layout of the
  approved mockup; stacked numeric channels, readable times and cursors come in
  the next steps. What you will see:
  - **One time axis, at the bottom only.** The time labels are no longer
    repeated under every state lane. Drag or scroll the axis row to pan and
    zoom; every track follows, as before.
  - **Compact state lanes with their name on the left.** A text-state lane is
    22 points tall, an on/off lane a 12-point strip, an event lane 22 points.
    The name sits in a column left of the plot (the plot's y labels share that
    column), instead of a header row above each lane. Text states are now pale
    tints with dark text, on/off is a filled strip for "on" and a thin line for
    "off", events are dark ticks: the mockup's colors, in light and dark.
  - **A state group that never squeezes the plot.** The lanes are grouped under
    a "4 state channels" header. The group takes at most 32 % of the time view;
    beyond that it scrolls inside itself. Click the header to collapse it to that
    one row and give the room to the plot. Hover it for what the gray "several
    states here" mark means — that text used to be a permanent orange line.
  - **Nothing moves under the pointer.** The value readout under the plot keeps
    its row even when you are not hovering, so the lanes no longer jump down a
    line; a readout too long for the window ends in "…". The spilled-file
    notice while loading does the same.
  - **The spectrum panel opens at 40 % of the window once it holds a result**
    (it stays resizable; before you compute, it is only as tall as its controls).
    The channel list sits right of the spectrum instead of over it, and "The
    time view or the settings changed…" no longer pushes the plot down when it
    appears, so "Compute PSD" stays where it was.

  Checked by tests at 1440 × 900: with 0, 4 and 20 state channels the plot keeps
  at least 55 % of the time view, and with a computed spectrum both the time plot
  and the spectrum are at least 200 and 150 points tall. **Assumptions to veto:**
  a text column that can be drawn as events or as state bands shows its choice as
  a small "events" / "bands" button next to its name; what was inferred, and
  from how many rows, is now in that button's tooltip rather than printed on
  screen. The name column is 184 points wide, as in the mockup, so the plot is
  about 140 points narrower than before. The gray "several states here" mark
  is the mockup's color, and in an on/off lane it sits next to a gray "on"
  strip: check in the smoke ritual that you can tell them apart. **Not in this change** (issue
  #18): the time view's channel list still floats over the top right of the
  plot, an empty plot still shows for a file with no numeric column, and "Fit to
  data" still leaves no margin at the edges.
- **The app has its new look, light or dark as your system is set.**
  This is the palette and the fonts of the approved mockup; the layout comes in
  the next steps. Before, the app always used egui's stock dark gray with blue
  buttons. Now:
  - It follows the operating system: switch macOS, Windows or Linux between
    light and dark and Glyde follows, without a restart. There is no theme
    setting.
  - Panels are cool graphite in dark mode and near-white in light mode, with
    hairline frames and rounded buttons. A toggle that is on (Overlay /
    Stacked in the spectrum bar) shows in the petrol accent.
  - Text is set in Inter, numbers in monospaced text in JetBrains Mono. Both
    are embedded (about 200 KB), so the app looks the same on every machine.
  - Numeric channels use the mockup's 8 colors, one set per theme, picked to
    stay apart for color-blind viewers too. Channels 1 to 3 keep their hue
    (blue, orange, green); channels 4 to 8 change. A channel keeps its color
    in the time plot, the channel list and the spectrum.

  **Known, temporary:** Inter is a little wider than the old font, so on a
  time axis that prints full dates (`2026-03-02T09:01:40`) fewer labels fit
  and some are left out. Showing times instead of full dates (later in this step) fixes it. State and marker lanes keep their current
  colors for now: the mockup's pale state tints are made for the taller
  bands of the new track layout and arrive with it.
  **Assumption to veto:** the mockup shows no error text, so error messages
  use a red picked here (the series red, darkened to read on the panel).

### Fixed
- **The downloaded Mac app no longer says it is "damaged".** On the v0.1.0
  dry run, opening `Glyde.app` from the `.dmg` showed "Glyde is damaged and
  can't be opened" with only a Move to Bin button. The cause was in how the
  `.dmg` was built: only the program inside was signed, not the app around it.
  The build now gives the whole app an ad-hoc signature, which needs no Apple
  certificate (v0.1 is still unsigned, as decided), and stops if that
  signature does not check out. macOS now shows its normal warning for
  unsigned apps, "Apple could not verify Glyde", which you get past once in
  **System Settings → Privacy & Security → Open Anyway**. The README and the
  release page now give these steps: the old right-click → Open trick no
  longer works on recent macOS versions. The Terminal command stays as a
  fallback.
  **To check:** download the `.dmg` from a release dry run, drag Glyde to
  Applications, open it: you see "could not verify", not "damaged".
- **A damaged or hand-made Parquet file can no longer keep an open busy for
  minutes.** Some ~1 KB files found by fuzzing made an open spin
  for up to almost ten minutes, with one processor core at full load and Cancel
  having no effect. Glyde now refuses them at once, with a message saying the
  file could not be read as Parquet. The fix is in the `parquet` library:
  Glyde moves from version 60.1.0 to 60.2.0, and nothing else in its
  dependencies changes except the `arrow` libraries that go with it.
  - All 42 such files are now torture-corpus cases 69–110, and a test checks
    that they are refused quickly, in memory and spilled to disk.
  - The same update clears the security advisory RUSTSEC-2026-0595, which
    started to block every CI run on 2026-11-25. It concerns writing
    *encrypted* Parquet files, which Glyde does not do.
  - Not fixed by this: a crafted file can still make Glyde run out of memory
    and crash (#25). Of the 33 known files, 17 still do (25 before), so it
    stays in the README's known limitations.

  **To check:** your usual Parquet files open as before.
- **The "first full view after a spilled load" speed check in CI no longer
  fails by chance.** Same problem and same fix as the first-plot and Parquet checks. This check opens an 8-million-row file too
  large for memory and fails the build if drawing the whole file the first
  time takes more than 100 ms. It timed one view: on a slow GitHub macOS
  machine that took 118 ms and blocked a change that does not touch this
  code; a re-run passed. It now times three first views (each on freshly
  built on-disk summaries, as right after opening a file), judges the
  fastest and always prints the three times. The 100 ms limit is
  unchanged. Nothing changes in the app.
- **Very finely timed data is drawn exactly where it was recorded.** Plot positions used to be counted in seconds since 1970, and at
  today's dates a computer number resolves those only to about a quarter of a
  microsecond. So `case-41-picosecond-resolution-index.csv` (six samples 1 ps
  apart) was drawn as one vertical line, and a file sampled at 1 MHz or faster
  looked jittered at deep zoom. The plot now counts time from the file's first
  sample, so every sample gets its own position down to the picosecond, and the
  axis labels show the file's exact times (`00:00:00.000000000001`, …). The
  deepest zoom-in (one sample interval) now also holds on
  microsecond-sampled epoch data, where it did not. How time is stored and how
  the readout shows it are unchanged. **To try:** open `case-41` → six
  separate points, labelled one picosecond apart. **Assumptions to veto:** the
  plot counts from the file's first row (nothing on screen shows this: labels
  and readout stay absolute times); the log line for a cluster fitted to the
  viewport now gives seconds from that first row, plus its exact ticks. Known
  limit, older than this change: a row with more than 9 decimals in a column
  that otherwise has at most 9 is still drawn in the wrong place (issue #21).
- **Files whose timestamps repeat no longer report a "gap" every second.** A log sampled faster than its timestamps change (whole
  seconds on a 10 Hz recorder, for example) has most rows sharing a
  timestamp. Before, Glyde then counted every real one-second step as a gap,
  and the bar under the toolbar said "89 gaps detected" for a file with one
  hole. Now the gap rule ("a step more than 10 times the usual step") ignores
  the repeated timestamps when it works out the usual step, so only the real
  hole counts. When more than half the timestamps repeat, the inference bar
  says so: **"gap rule uses the median of non-zero steps (N repeated
  timestamps)"**. If every timestamp is the same, there are no gaps. The plot
  now breaks its line at exactly the gaps the count reports (before, such a
  file was drawn with no break at all). Repeated timestamps are still
  counted and flagged as before. To try it: open
  `testdata/corpus/case-63-repeated-timestamps-gap-median.csv` (900 rows, one
  61-second hole): it should say "1 gap detected" and show the line above
  next to the sampling class. **What else changes, by your decision:** on any
  file with *some* repeated timestamps (but fewer than half), the gap rule
  now uses the step without them too, so a few gap counts may go down
  slightly. The sampling class and the estimated sampling rate are
  unchanged: they still use every step.
- **The cache folder no longer grows forever.** To reopen files
  instantly, Glyde keeps a copy of their samples and overviews in its cache
  folder. Before, nothing was ever removed: 7.5 GB after three weeks on your
  machine. Now, each time Glyde starts, it trims that folder in the
  background to **a tenth of your free disk space plus what the cache already
  holds, never more than 10 GB**. The files you have not opened for the
  longest time go first; reopening a file counts as using it. Caches of files
  you have since edited, moved or deleted are never used again, so they age
  out first. A file's caches are always deleted together, never one channel
  at a time. Half-written cache files left by a crash are deleted too. Each
  start writes the cap and what it deleted to the log.
  - **One-time effect:** the cache files of multi-channel files got new
    names, so the first reopen of each file after this update rebuilds its
    cache once (as fast as a first open). The old files are never used again
    and are trimmed like any other unused cache.
  - **Where the folder is:** macOS `~/Library/Caches/com.glyde.Glyde/index`,
    Linux `~/.cache/glyde/index`, Windows
    `%LOCALAPPDATA%\glyde\Glyde\cache\index`. Deleting it by hand is always
    safe.
  - **How to test:** with the cache folder over its cap (on your machine,
    with 13 GB free, the cap is about 2 GB), start Glyde and wait a few
    seconds → the folder shrinks to the cap. Open a file you used before →
    it still opens from the cache.
  - **Assumptions, for you to veto:** the numbers (one tenth, 10 GB) are
    mine; the issue only suggested "min(10% of free disk, N GB)". I count the
    cache's own size as usable space, otherwise a full cache on a nearly full
    disk would shrink its own cap to almost nothing. Trimming happens only at
    startup, as the issue asked, so one long session can go over the cap
    until the next start. To know what you used recently, Glyde sets the
    "modified" date of a cache file to now each time it reuses it (you can
    see this in Finder); access dates are not reliable on most systems.
    Files used in the last minute are never deleted, even over the cap, so
    an open in progress keeps its caches. A file that a *second* running
    Glyde opened more than a minute ago is not protected: on macOS and Linux
    that window keeps working (the space comes back when it closes the
    file), on Windows the deletion fails and is retried at the next start.
- **Glyde no longer underestimates how much memory a file needs.** Before opening a file, Glyde estimates its memory use and opens it
  in memory only if the estimate fits the budget (25% of RAM, at most 4 GB).
  Larger files go to the disk cache instead. The estimate left out the
  overview of each channel and the second copy of the samples that Glyde
  builds just after loading. As a result, real use was about twice the
  estimate, and the 269 MB gearbox Parquet file peaked at 98% of the 4 GB
  cap. Two changes:
  - **Less memory:** every channel of a file now shares one copy of the time
    axis instead of each loading its own. On the gearbox file the peak drops
    from about 3.5 GB to about 2.6 GB (Linux measurement).
  - **An honest estimate:** it now includes everything Glyde holds after an
    open, and for CSV also the partial plots shown while loading. A test now
    fails if the measured peak goes above the estimate, for a CSV and a
    Parquet file with mixed columns (numbers, integers, true/false, states).
  - **Assumption, for you to veto:** the estimate is deliberately generous.
    For CSV it is about 2–3× the measured peak, for Parquet about 1.5×. A
    file near the limit therefore uses the disk cache a little earlier than
    strictly needed. That path is slower to open but cannot freeze the
    machine. On a 16 GB machine both showcase files (155 MB engine CSV, 269 MB
    gearbox Parquet) still open in memory. On an 8 GB machine (2 GB budget),
    the engine CSV now uses the disk cache. Before, it opened in memory and
    could peak near or above the budget.
  - **What you will notice:** a 1 GB CSV with 8 numeric columns now uses
    the disk cache on a 16 GB machine. Its first plot appears after about
    2.9 s instead of 0.25 s (the known slowness of that path, issue #3).
    Opening it in memory used to peak at 4.2 GB (Linux measurement), within
    about 1% of the 4 GB cap on a 16 GB machine, with no room left for the
    window. A 1 GB
    Parquet file of the same shape now takes about 4.2 s to open instead of
    1.6 s, for the same reason.
  - To try it: open `03_gearbox_cms_bursts.parquet` (see
    `testdata/showcase/README.md`) → Activity Monitor stays well under 4 GB.
    Developers can compare estimate and measured peak for any file with
    `open_perf --fixture <file>`, which now prints `estimated_mb`,
    `open_peak_rss_mb` and `derived_peak_rss_mb`.
  - Not covered yet: memory the app keeps from earlier files and the window
    itself are outside the estimate, as before.
- **The very-large-number warning now appears while a big file is still
  loading.** Before, the *Precision: …* line only
  showed up once the whole file had been read, although the partial plot
  drawn during the load was already rounding those numbers. Now the
  loading bar (under the time-column picker) shows it as soon as such a
  number has been read, worded *Precision (rows read so far): …* because
  the count can still grow. When the load finishes, the usual line with the
  whole file's count replaces it.
  - To try it: open a large CSV (a few hundred MB or more, so the load
    takes a few seconds) with a column holding a number above
    9,007,199,254,740,992 in its first rows → the line appears during the
    load.
  - Files too large for memory: the partial plot during the load only shows
    the first 200,000 rows, so the count during the load covers those rows;
    the final count covers the whole file.
- **Very large whole numbers are now flagged when the plot rounds them.** A plot line can hold whole numbers exactly only up to
  9,007,199,254,740,992 (2⁵³). Larger ones (IDs, counters, nanosecond
  timestamps stored as a data column) are drawn slightly rounded. Before,
  this was only in the log, once per value. Now the inference bar shows one
  line per affected column, always visible even when the bar is collapsed,
  for example: *Precision: 3 values in "value" exceed ±2⁵³ and are rounded
  in the plot; the cursor readout shows them exactly.* The log has one
  warning per column with the exact count. The data itself is not changed:
  the cursor readout still shows each number digit for digit.
  - Works the same for CSV and Parquet, and for files too large for memory.
  - To try it: open `testdata/corpus/case-50-i64-beyond-2-53.csv` → the
    precision line names `value`. Hover a point → the readout shows the full
    number (e.g. `9223372036854775807`).
  - Not covered here: a whole-number column with **blank cells and** very
    large numbers is still a text column (see the blank-cells entry below). Making
    it plottable needs a decision from you (issue #16).
- **Blank cells in a numeric CSV column are now gaps, not a reason to turn
  the column into text.** Before, a single empty cell (a sensor
  dropout, a channel that starts late) moved the whole column off the plot
  and into a text lane, without saying why. Now an empty or whitespace-only
  cell is read as a missing sample: the column is plotted, with a hole where
  each blank is, exactly as if the file said `NaN` there. The holes are
  listed with the other NaN runs, and the log says how many blank cells
  were read as missing in each column. Nothing is filled in or interpolated.
  - A whole-number column with blanks is now shown as a decimal column,
    the same as a column with `NaN` cells, because whole numbers have no
    "missing" value.
  - Exception, to protect exact values: a whole-number column with blanks
    and at least one very large number (beyond 9,007,199,254,740,992, e.g.
    IDs, counters or nanosecond timestamps) stays a text column, as before.
    A decimal column could not hold those numbers exactly and would round
    them without telling you. The log says why (a warning). Making such a
    column plottable is your decision (issue #16).
  - Assumption to veto by testing: a true/false (or 0/1) column with blank
    cells still becomes a text lane, as before. Whether it should get gaps
    instead is your decision (issue #14).
  - Unchanged: a column that is blank on every row is still a text column,
    and a numeric column with text such as `ERR` (corpus case 46) is still
    text. Whether such text should become flagged gaps too is your
    decision (issue #15).
  - To try it: open `testdata/corpus/case-62-blank-cells-numeric-column.csv`
    → `value` and `count` are plotted with holes, not shown as text; `id`
    (very large whole numbers) and `unused` (all blank) stay text. The
    automated check that locks this is `tests/blank_cells_integration.rs`;
    the corpus file's own expectation checks only the general open result
    (delimiter, rows, sampling), not column types.

### Changed
- **New plan: a first public release (v0.1.0) in three steps.**
  `docs/ROADMAP.md` now holds only the work left before v0.1.0: (1) a
  handful of correctness and stability fixes, (2) a redesign of the look,
  the layout of the time view (state channels included), measurement
  cursors and the icon, mockup first, (3) a security review, user
  documentation and the release itself. Each item links its GitHub issue,
  grouped in the `v0.1` and `v0.2` milestones. The old
  M0–M9 roadmap is kept unchanged in `docs/history/ROADMAP-M0-M9.md`.
  Nothing changes in the app.
  - Decisions recorded from the maintainer (2026-11-11): performance is
    enough for v0.1 and the measured budget misses become known limitations
    in the release notes; outlier flagging and the anomaly gutter move to
    v0.2; measurement cursors enter v1; v0.1 ships unsigned.
- **The "first plot" speed check in CI no longer fails by chance.** This check opens a 1 GB CSV on GitHub's shared machines and
  fails the build if the first plot takes more than 10 s. It timed a single
  open, which landed right around 10 s, so builds failed now and then on
  changes that had nothing to do with opening files (2 of 13 runs on
  `main` on 6–7 November). It now times three opens and judges the
  fastest, and it always prints the three times so the margin is visible
  in the CI log. The 10 s limit is unchanged. Nothing changes in the app.
  - Known limit: on a slow day for GitHub's machines even the fastest open
    can land near 10 s, so a rare false failure is still possible until the
    first plot itself gets faster (issue #3).
- **The Parquet "index build" speed check in CI no longer fails by chance.** Same problem and same fix as the first-plot check above.
  This check opens a 1 GB Parquet file and fails the build if it takes more
  than 10 s. It timed one open: usually about 3 s, but on a slow GitHub
  machine it took 10.7 s and 10.8 s, and it blocked a change that does not
  touch Parquet at all. It now times three opens, judges the fastest and
  always prints the three times. The 10 s limit is unchanged. Nothing
  changes in the app.

### Added
- **Click a cluster to zoom into it.** On a file with gaps, a single click on
  the plot where data exists fits the time axis to that stretch of data (the
  samples between the neighbouring gaps). A click inside a gap, or on a file
  without gaps, does nothing; double-click still resets to the full view. It
  only moves the view: data and analysis are untouched, and it works on the
  compressed axis too.
  - Assumptions made: a single click is the trigger (no modifier key), only the
    time axis moves (the vertical range is left as it is), and "cluster" means
    the run of samples between two detected gaps (Δt > 10× median).
- **Showcase files: see the whole app in three opens.** `testdata/showcase/`
  holds a generator for three realistic synthetic logs, plus a guide that says
  what to look at and when:
  - an engine test bench CSV that opens in memory,
  - a 1.2 GB PV inverter CSV that spills to disk,
  - a Parquet file of periodic 25 kHz vibration captures with a gearbox
    bearing fault growing through the day.

  Together they cover booleans, states, markers, long and short holes, gaps
  (with and without `Compress`), steep and slow signals, outliers and known
  PSD peaks. The data files are generated locally and are not committed. Run
  `python3 testdata/showcase/generate.py` (needs `numpy` and `pyarrow`). This
  is a developer tool only and changes nothing in the app.
- **Compress the gaps in a file that is mostly gaps (SPEC §2.3).** When the
  gaps in a file's time column cover more than half of its time span, a
  discreet `N gaps detected · Compress` control appears above the plot.
  Clicking it collapses every gap to the same narrow width, marked by a
  dashed break line labelled with the real length of the gap (`⫽ 2.8 h
  gap`), so the clusters of data between gaps become readable. Axis labels
  inside a collapsed gap read `⫽` instead of a time. `Expand` goes back.
  The plot never switches by itself: the true-to-scale axis stays the
  default. This changes only how the plot is drawn; the data, the cursor
  readout (still the real timestamp and value) and the analysis (PSD uses
  the real timestamps) are untouched. Toggling keeps the part of the file
  you were looking at.
  - Assumptions made: a collapsed gap is 2% of the width of the data
    between gaps. The control is not offered when the file also has
    on/off or text channels (their lanes under the plot are not drawn on
    the compressed axis yet), when the time column is not in order, when
    it has more than 100,000 gaps, or when most timestamps repeat (then no
    gap can be measured); Glyde logs which of these applied.
    Clicking a cluster to zoom to it is a separate roadmap item.

### Changed
- **A gap in the data now looks like a gap on the plot.** The time axis was
  already truthful (a pause in recording takes up its real width), but the
  plot still drew a straight line across the hole as if the signal had
  continued. A line is no longer drawn between two samples that are more
  than 10 times the typical sample spacing apart (the same rule that counts
  "gaps" in the inference bar). Every sample is still plotted and nothing in
  the data changes; only the line over the empty time is gone. Try
  `testdata/corpus/case-40-segmented-three-bursts.csv`: three separate bursts.
  **Assumptions made (please veto by testing the app):**
  - SPEC §2.3 says "a gap looks like a gap" without saying how; I read it as
    "break the line", the same way a missing (NaN) value already breaks it.
  - When most timestamps repeat (e.g. whole seconds on a 10 Hz log), the
    typical spacing is zero and the rule would break the line at every step;
    in that case the line is not broken at all, and the log says so.
  - The compressed-axis `[Compress]` button, clicking a cluster to fit it,
    and the anomaly gutter are separate roadmap items and are not in this
    change.

### Fixed
- **Every column now has a name you can tell apart.** A
  column whose header is empty used to appear as a colored dot with no
  name, and its readout as `: 1.1`; it is now named after its position
  (`column_1`), as columns of a file without a header already are. Two
  columns with the same header (`value`, `value`) are now shown as `value`
  and `value (2)` everywhere: legend, readout, spectrum, time-column picker.
  A column in which every cell is empty, typically the phantom column a
  line-ending delimiter creates, used to be drawn as an empty, unlabelled
  lane. It is now left out of the plot and listed under "1 column not
  loaded — view details", with the reason. Try `testdata/corpus/` cases
  16, 17 and 20.
  - Assumptions made: the issue mentioned keeping the original header text
    in a tooltip; the original is only in the log for now. A column whose
    cells are all empty is left out whether or not it has a name (for
    example "Body temperature deviation" in a sleep-tracker export), since
    it has nothing to draw; it is always listed as not loaded.
- **A lone reading can no longer be missed, and an empty channel says so.** A reading with nothing to connect to (a file with a single
  row, or one good value between missing ones, such as a sensor that comes
  back for a moment during a dropout) used to be a tiny dot that was easy
  to overlook. It is now drawn as a marker twice as large, in the channel's
  color. A channel whose values are all missing used to be listed in the
  channel picker like any other while nothing appeared on the plot; it is
  now listed as `name — all missing`. Try
  `testdata/corpus/case-19-single-data-row.csv` and
  `testdata/corpus/case-52-all-nan-series.csv`.
- **Channels no longer get near-identical colors.** Colors
  used to be picked by stepping around the color wheel, which put some
  channels almost on top of each other (in the engine test-bench file,
  `Coolant temp` and `Combustion cycles` were both magenta). Channels now
  take their color from a fixed set of nine clearly different colors (blue,
  orange, green, red, purple, brown, pink, cyan, olive), in order. From the
  tenth channel on, the same nine repeat lighter, then darker. Every
  channel's color changes once with this update; the spectrum view and the
  channel picker use the same colors as the time plot.
- **The bar under the toolbar now shows the sampling rate.**
  Next to how the time column was classified it now says how fast the file
  was sampled, e.g. `sampling: Uniform · 25 kHz`, or `median 1 kHz` when
  the file is made of separate bursts. For slow logs it says `every 15 min`,
  and for irregular data the typical spacing (`median Δt 1.5 s`). This is
  the quickest check that the time column was read correctly: a wrong unit
  shows up as a rate 1000 times too high or too low. Before, the rate only
  appeared after computing a spectrum.
- **Glyde now tells you when it had to replace unreadable characters.** When some bytes of a text file are not valid in its encoding,
  Glyde replaces them with the `�` symbol so the file still opens. That
  used to happen silently: the bar under the toolbar showed the encoding as
  certain. Now it says, next to the encoding, how many characters were
  replaced (`1 invalid character replaced with �`), opens by itself, and
  offers the other encodings in one click, since this is often the sign
  that the encoding was guessed wrong. If you picked the encoding yourself,
  the count is still shown. Try
  `testdata/corpus/case-12-invalid-byte-sequences.csv`. Files you opened
  before this version are read again once, because the saved copy Glyde
  keeps for a fast reopen did not record this count.
- **No more stray marks in the middle of a pause in recording.** Zoomed out, the plot used to draw a short vertical bar in the
  middle of a time gap, at a time where the file has no sample (for
  example halfway through the two 3-minute pauses of the engine test-bench
  showcase file). That bar mixed values from before and after the pause.
  Now the readings on each side of a gap are drawn on their own side, so a
  gap stays empty at every zoom level, and every reading is still shown.
  Gaps narrower than one pixel on screen are left as they are (there is no
  room to show anything inside them).
- **A `;`-separated file written with decimal commas now opens even when it
  has no date column.** A file such as
  `time;pressure` / `0,5;1,25` / `1,0;1,30`, typical of a European export
  with a time column in seconds, used to fail with "single-column file":
  Glyde did not recognise `0,5` as a number when looking for the header
  line, so it took every line for a header and found no data. Such a file
  now opens with its header and its numbers. Separately, a file in which no
  line looks like data at all could crash Glyde when it was too large to
  fit in memory; it now shows the same "nothing to plot" message as a small
  one.
- **The delimiter of a large CSV is no longer flagged as a guess.** On every CSV larger than 1 MB (in practice, almost every real
  file) the bar under the toolbar used to open by itself with "low
  confidence — review below" on the delimiter, even when every line was
  perfectly consistent. Glyde reads the first 1 MB of the file to work out
  its format, and that 1 MB usually ends in the middle of a line; that
  half line was counted as a row with too few columns. It is now left out
  of the check, so a clean file reports its delimiter at high confidence
  whatever its size, and the bar only opens when something really is
  uncertain. Nothing changes in how the file is read.
- **A newly opened file is always shown in full.** If you had
  panned or zoomed the previous file, the next file used to open on the
  previous file's time range; when the two files did not overlap in time,
  the new one looked empty until you pressed "Fit to data". Now every file
  you open (and every re-reading after a one-click correction) starts
  fitted to its whole time span, with the on/off and text lanes aligned to
  it, and on the true-to-scale axis even if the previous file was shown
  with its gaps compressed. While one file is loading, the view you pan to
  is kept when the loading completes.
- **A single `Infinity` value no longer blanks the whole plot.**
  One `Infinity` or `-Infinity` reading in one channel (a common way for a
  logger to write an overflow) used to make the time plot empty: every
  channel disappeared, the clean ones included, and the vertical axis lost
  its labels. Now the vertical range follows the real (finite) values only,
  every channel is drawn, and each infinite reading is shown where it
  happened as a small triangle at the top edge of the plot (`+Infinity`) or
  the bottom edge (`-Infinity`), in the channel's color. The line breaks at
  an infinite reading, as it already did at a missing (NaN) one. The data
  is unchanged; the cursor readout still shows the exact value. Try
  `testdata/corpus/case-44-infinities.csv`.
  - Assumption made: the issue asks for "a marker at the plot edge"; I drew
    a triangle pointing out of the plot. When zoomed out so that one pixel
    column holds both normal values and an infinite one, that column's bar
    is drawn up to the edge, next to the triangle.
- **Updated the Parquet reader to close four published security advisories
  in its compression library.** The zstd decompressor that Parquet files use
  had four advisories published against it (RUSTSEC-2026-0391, -0398, -0403,
  -0410), and the automatic license-and-advisory check started failing on
  every change. The fixed version needs a newer Parquet reader, so Glyde now
  uses it (version 60 instead of 54). Opening Parquet files works as before:
  every existing test passes unchanged, and opening the 1 GB benchmark file
  is no slower (about 4% faster on a development Mac).
- **A file too large for memory no longer copies its whole-number columns
  into memory.** When a file is kept on disk because it does
  not fit in memory, the plot still needs each column's values as decimals.
  A decimal column is read straight from the disk, but a whole-number
  column was converted into a full decimal copy held in memory: 8 bytes per
  row per such column, on exactly the files whose size is the problem.
  That copy is now written to disk, next to the zoom index, in the same
  pass that builds the index, and read from there. What you see is
  unchanged. Such a file uses up to 8 bytes per row per whole-number column
  more disk while it is open, and that much less memory.
  - Limitation: when there is not enough free disk to build the zoom index
    at all (Glyde checks first), the copy is made in memory as before.
- **Opening a file spends less time checking its time column.** After reading a file, Glyde checks its time column for gaps,
  regular sampling and order, in a step that cannot run in parallel. It
  used to read the whole column four to seven times for that, depending
  on the file. It now reads it three times, each pass about twice as fast:
  on the 1 GB Parquet benchmark file the step takes 0.14 s instead of
  0.25 s. CSV files get the same speedup, because the check is shared.
  Nothing changes in what it finds.
  - On the reference MacBook Air, opening that 1 GB Parquet file and
    building its zoom index now measures 0.74 to 0.88 s, within the 1 s
    per GB budget. The 1.5 to 2 s in the issue were measured while the
    machine was swapping heavily. Two runs of the same code still differ
    by about 15%, so the budget holds only with that margin.
- **The first view of a file too large for memory appears sooner.** Such a file is kept on disk while you work. To draw its whole
  length, Glyde reads a little of every channel at every screen column,
  and it used to read two separate places on disk for each. When the
  computer no longer holds those places in memory (memory is short, so it
  has already dropped the files Glyde just wrote), every one is a slow disk
  read: on the 3.2 GB file of the issue, opened on a 16 GB machine busy with
  other apps, the plot said "Updating…" for about 3 seconds.
  It now reads one place fewer for each, and the picture is exactly the
  same. Measured on 8 channels of 8 million rows: from 1.4 s to about half
  a second when the disk has to be read, and from 17 ms to about 11 ms when
  the file is still in memory. Files that fit in memory are not affected.
  - Not measured on the issue's file itself: on a file shaped like it
    (37 million rows), it reads about 30% fewer places from disk, so a
    projection, not a measurement, puts the issue's 3 seconds at roughly
    2. An exact picture needs at least one read per screen column of every
    channel. Two ways to go further are written up as issues: one done
    by a later change in this same batch, and #1, which needs your
    decision.
  - **Trade-off to veto:** once such a file is in memory, panning it is
    2 to 5% slower (a few hundredths of a millisecond per frame), because
    each screen column now reads a few more values itself.
  - Try it: with other apps using most of the memory, open a file of
    several GB and time how long "Updating…" stays on the first full view.
- **A stretch that is almost flat can no longer vanish from the plot.** When a screen column's values differ by less than the screen can
  show (for example a channel decaying towards zero, like `torque` in
  `measures_v2.csv`), its vertical bar has no height, and the graphics
  library drew such a bar as nothing at all: whole stretches with data
  looked empty. The joining lines added earlier already draw most of
  these stretches. This fixes the rest, a column whose first and last
  values are missing (NaN), which has no joining line to lean on: its bar
  is now drawn as a dot as wide as a line.
  - **Assumption to veto:** the issue offered two looks for this case, the
    larger dot used for an exactly flat column, or a bar stretched to one
    pixel. This uses neither: a zero-length line drawn the way most drawing
    programs draw one, as a small dot as wide as the line. The big dot
    keeps meaning "exactly flat", and nothing is stretched.
- **The plot stays smooth under the mouse when the time column is not in
  time order.** Some files have a time column that restarts
  at zero, for example once per test run, and Glyde keeps their rows in
  file order. On such a file, every frame with the mouse over the plot
  searched the whole time column for the sample under the pointer: about
  85 ms per frame at 37 million rows, so moving the mouse felt sluggish
  (about 12 frames per second). Glyde now builds a small summary of the
  time column while the file loads (about 9 MB for 37 million rows), and
  the search skips every stretch of rows that cannot hold a closer sample.
  The readout shows exactly the same sample as before, ties included.
  - Try it: open a file whose time column restarts (or pick such a column
    with the time-column picker) and move the mouse over the plot.
  - **Assumption to veto:** the issue offered two ways to do this, a
    sorted copy of the time column (150 to 300 MB at 37 million rows) or a
    search limited to what is on screen. This uses neither: the small
    summary above, which finds exactly the sample the old search found and
    costs about 9 MB.
- **"Fit to data" no longer freezes the app on a large file.**
  On a 3.2 GB file stored on disk, the click froze the whole window for up
  to 6 seconds, because it went through every value of every shown channel
  at the moment you clicked. Glyde now works out each channel's range once,
  in the background while the file loads, mostly from the zoom index it
  builds anyway, so the click responds immediately. The result is exactly
  the same as before: the whole time span, and the full range of the shown
  channels' values, with missing values (NaN) and infinities left out. The
  first frame of a file whose timestamps are not in time order also no
  longer works out the time span on the spot.
  - Try it: open a large file, zoom far in, click "Fit to data": the whole
    file is back at once.
- **The "first plot" speed benchmark no longer crashes when it runs more
  than once on the same machine.** Nothing changes in the app.
  The benchmark opens the same 1 GB file again and again. Since reopening
  an unchanged file became instant (it is served from the cache, without
  reading the file), every open after the first one was a reopen: nothing
  was read, so the benchmark had no first plot to time and stopped with an
  error. Each timed open now starts from an empty cache, so every one is a
  real first open, which is what the 2-second budget is about. It never
  failed in CI, probably because CI's machine has less memory and does not
  keep that file in the cache.

### Changed
- **A file too large for memory takes much less disk while it is open.** Glyde keeps such a file on disk with a zoom index next to
  it. The finest level of that index (one entry per 8 values, most of its
  size) is no longer written: the plot stopped reading it earlier,
  and reads the values themselves instead. The picture is exactly the same.
  On the 1 GB benchmark file, the index went from 1.75 GB to 0.6 GB on
  disk. On a 3 GB file with 11 channels, it is about 4 GB less, which is
  also the space Glyde checks for before building the index at all, so a
  nearly full disk now gets the fast index where it used to get none.
- **Groundwork for opening Parquet files too large for memory.** Nothing changes in the app yet. A file too large for memory is
  kept on disk while you work, but only in the four kinds of column a CSV
  file has (true/false, whole numbers, decimals, text). A Parquet file also
  has narrower kinds, such as small integers and single-precision decimals.
  Those can now be kept on disk too, in their own kind, never converted to
  a wider one. Each reads back exactly as it does from memory, and goes
  through a time sort with its row like the others. No CSV file can produce
  these kinds: only the Parquet change that follows uses them.
- **The zoomed-out time plot now draws a continuous trace instead of a
  dashed one.** At zoom levels where each screen column holds
  only a few samples, a steep signal used to look dashed, with holes that
  looked like missing data although nothing was missing (for example
  `torque` in `measures_v2.csv`). Now a short line joins each column's last
  sample to the next column's first sample: the rule digital oscilloscopes
  use ("peak detect + vectors"). That line is exactly the one drawn between
  those two samples when you zoom all the way in, so nothing is invented.
  Every column still shows its full min-to-max range, so no peak can
  disappear, and a missing value (NaN) still breaks the trace, as before.
  - Try it: open `measures_v2.csv`, show only `torque`, and zoom until the
    view covers about 0.2% of the file. The trace is continuous. Zoom in
    further and it turns, without a jump, into the line through the
    individual samples.
  - Cost: the zoom index is about a quarter larger, in memory and on disk
    (about 11 instead of 9 bytes per sample per channel). Zoom indexes
    that older versions cached on disk are rebuilt once, automatically, the
    first time you reopen each file, so that one reopen is a little slower
    than the ones after it.
  - Side effect, for the better: stretches that are almost flat but not
    quite (for example `torque` decaying towards zero) used to
    show nothing at all, because each column's bar was too short to draw.
    The joining lines now draw them. On a test signal like that, at 2 to
    10,000 samples per column, no column with data is left empty any more
    (before: 85% to 98% of them were).
- **CI is much faster: the performance job drops from ~80–90 minutes back
  to an estimated ~15–20.** Nothing about what is measured or enforced
  changed: the same benchmarks run against the same budgets, on code built
  exactly like the binary you ship. Two causes were fixed:
  (1) the benchmark build carried debugging information, which does not
  change the code but made the final optimization step ~7x slower — once
  Parquet support added a large library to it, that step alone took 37
  minutes; (2) the job's build cache had gone stale and was rebuilding the
  whole GUI library tree from scratch on every run. Also, pushing a new
  commit to a pull request now cancels the still-running CI for the
  previous commit instead of letting both run.

### Added
- **Parquet files too large for memory now open.** A Parquet
  file whose columns do not fit the memory Glyde allows itself (a quarter
  of the computer's memory, at most 4 GB) used to be refused. It is now
  kept on disk while you work, as a CSV file of that size already was, and
  everything about it is the same as if it had fitted:
  - the same columns, in the same kinds (small integers stay small
    integers);
  - the same gaps where values are missing;
  - the same time column choice, and the same corrections in the
    inference bar, sorting by time included.

  Before writing anything, Glyde checks there is enough free disk, and
  refuses with the numbers if there is not. Memory stays small: about
  40 MB at its peak for a 1 GB file. Opening is slower than in memory:
  about 5 seconds for 1 GB on the reference MacBook Air (its disk nearly
  full), mostly spent writing to disk.
  - **Assumption to veto: this is outside SPEC §5's budget** for building
    a Parquet file's index (10 s per 10 GB, so about 1 s per GB). The
    choice made here is that opening such a file slowly is better than
    refusing it, which SPEC §5.1 also forbids ("offers the affordable
    alternative"). Making it faster is issue #2; if you would rather keep
    refusing these files until it is within budget, do not merge this.
  - Try it: open a Parquet file larger than a quarter of your computer's
    memory.
- **Parquet time columns stored as plain numbers or text now become a real
  time axis, exactly as in a CSV (milestone M7, last item).** Many tools
  write the time as a plain number (seconds, milliseconds, microseconds or
  nanoseconds since 1970, a LabVIEW timestamp, an Excel date) or as date
  text, instead of Parquet's own timestamp type. Before, such a file was
  plotted against those raw numbers; now the plot shows dates and times,
  in UTC for epoch numbers. Glyde decides this with the same rules it uses
  for CSV, so the same values give the same answer in either format:
  - a number column that runs backwards or never advances is still treated
    as a signal and plotted against the row number, as before;
  - a whole-second value that could also be a LabVIEW timestamp is shown
    as "low confidence" in the inference bar, as in CSV;
  - a timestamp-format correction now applies to such a column (before,
    Parquet ignored it). It still does not apply to a column of Parquet's
    own timestamp type, whose type already says what it is.
  - **Assumption to veto:** a decimal number column with whole values (for
    example `1772352000.0`) is read like the same whole numbers. In a CSV,
    the text `.0` counts as a hint that the value is a LabVIEW timestamp.
    A Parquet decimal column has no text to carry that hint, so Glyde
    doesn't use it. If the corrected format can't read the column, Glyde
    plots against the row number and says why, instead of refusing to open
    the file.
  - Try it: open `testdata/corpus/case-61-parquet-epoch-milliseconds.parquet`
    and the axis shows 2026-03-01 08:00:00 onwards.
- **Parquet files open faster, and whole-number columns use the file's
  own summaries for the zoomed-out view (milestone M7, fourth item).**
  - **Faster opening:** a Parquet file's columns are now read in
    parallel. On the reference MacBook Air M1, reading a 1 GB file went
    from about 1.0 s to about 0.5 s, and the whole open, plot included,
    from about 2.0 s to about 1.5 s.
  - **The file's own summaries:** Parquet stores a min/max for every
    block of rows. For whole-number columns, Glyde now uses them for the
    most zoomed-out levels of the plot instead of recomputing them. This
    only happens when the result is guaranteed to be identical, and the
    plot looks exactly the same.
  - **Not met yet:** the target for opening Parquet is 1 s per GB on the
    M1, and it measured about 1.5–2 s. That machine was busy and swapping
    during the measurement, so the real number may be better. The gap is
    part of the v0.2 performance work. CI now times a 1 GB Parquet open on every
    change, so it can only get faster from here.
  - Decided by you, listed here so you can check:
    - **Decimal (float) columns do not use the summaries.** Parquet's
      float summaries skip missing (NaN) values without counting them,
      and Glyde must know exactly where missing data is.
    - The summaries are not used when the file's blocks of rows are not
      all the same size (Spark, DuckDB and partitioned folders usually
      are not), after **[Sort]**, or when a summary is missing or written
      in an old format. In those cases the plot is computed as before,
      and the log says why.

- **A folder of Parquet files now opens as one dataset (milestone M7,
  third item).** Tools like Spark, Hive, pandas and DuckDB often save a
  dataset as a folder of Parquet files split by day or site, such as
  `date=2026-01-01/part-0.parquet`. Choose **File → Open folder…**, or
  drag the folder onto the window, and every file is read in name order,
  so `date=…` folders arrive in date order. The folder-name values
  (`date`, `site`, …) become text columns of the dataset, so you can see
  which file each row came from. Nothing is dropped silently. To try it,
  open the folder `testdata/corpus/case-55-partitioned-parquet-directory`:
  you get 6 rows over two days, with one gap and a `date` column.
  - The RAM check covers **all** the files before any data is read, so a
    folder that does not fit is refused up front, with the numbers.
  - Reopening a folder after you rewrite one of its files rebuilds the
    plot. A cached plot is never shown for files that changed.
  - Assumptions you can veto:
    - **Every file must have the same columns, of the same types, and the
      same folder keys.** If one differs, the open is refused with a
      message that names the file. Glyde does not try to merge them.
    - **Spark/Hive bookkeeping is ignored**: anything whose name starts
      with `_` or `.` (`_SUCCESS`, `_temporary/`, `.crc` checksums).
      Other files in the folder that are not Parquet (a stray CSV, a
      README) are skipped too. Both counts go in the log.
    - **Files are read in name order, and rows are never reordered.**
      If that order is not time order (for example `hour=10` sorts
      before `hour=9`), the out-of-order warning appears and **[Sort]**
      fixes it, as for any file.
    - **Folder values are decoded as Hive writes them**: `10%3A00` reads
      as `10:00`, and Hive's "no value" folder
      (`__HIVE_DEFAULT_PARTITION__`) becomes an empty label.
    - **A folder key that is also a column name inside the files** (for
      example a `date=` folder over files that already have a `date`
      column) refuses the open, because Glyde cannot tell which one you
      mean.

- **Parquet columns with missing values, and categorical (dictionary)
  columns, now open (milestone M7, second item).** Until now the
  inference bar listed them as "not loaded". A missing value in a number
  column is now a **gap in the line**, exactly like an empty cell in a
  CSV: never filled in, and flagged as a missing-data run. A categorical
  text column (Parquet's dictionary encoding, common for state or mode
  columns) shows in the state timeline as labeled bands, like any text
  column. To try it: open
  `testdata/corpus/case-54-parquet-with-nulls.parquet` (two gaps in
  `value`) and `case-56-parquet-dictionary-strings.parquet` (an
  idle → running → fault lane). Assumptions you can veto:
  - **Whole-number columns with missing values are shown as decimals**,
    so the gaps can be drawn (a whole-number type has no "missing"
    value). Every value present is unchanged. This only happens when
    every value converts exactly. If a column holds integers too large
    for that (beyond about 9 million billion), it stays "not loaded" with
    that reason, rather than being rounded.
  - A missing value in a text column is an **empty label**, and a
    true/false column with missing values is shown as the text "true",
    "false" or empty. Both are what a CSV with blank cells gives you.
  - A timestamp column with a missing timestamp cannot be the time axis.
    The file is plotted against row numbers instead, and the inference bar
    says why ("\"t\" has no timestamp on row N…"), flagged
    low-confidence.
  - A categorical column whose categories are numbers rather than text is
    still listed as "not loaded".
- **Parquet files open (milestone M7, first item).** Dropping or picking a
  `.parquet` file no longer fails with "unrecognized format". Glyde reads
  the file's own schema, so nothing about the layout is guessed: the
  inference bar shows encoding "n/a" and no delimiter or decimal
  separator. Every number column keeps its exact type (an `int64` stays an
  `int64`, a `float` stays a `float`). True/false columns and text columns
  go to the state timeline, as they do for CSV. A Parquet timestamp column
  becomes the time axis, shown as `timestamp format: parquet_timestamp`,
  with its timezone honored (a `UTC` column reads `timezone: +00:00
  (honored)`, and a column in a named zone such as `Europe/Rome` keeps the
  right offset on each side of a daylight-saving change). PSD and the
  state timeline work on it like on a CSV. To try it: open
  `testdata/corpus/case-53-clean-parquet-timestamp.parquet`, then one of
  your own Parquet files. Limits for now, each tracked:
  - **Columns with missing values, and dictionary-encoded text columns,
    are not loaded yet.** The next M7 item adds them. Until then the
    inference bar says "N columns not loaded — view details" and lists
    each one with the reason, and so do columns of types Glyde cannot plot
    (decimals, dates, binary, nested data). No column is dropped without
    saying so.
  - **A Parquet file too large for Glyde's memory budget is refused** with
    the sizes, instead of being cached on disk the way a large CSV is.
  - The plot appears when the whole file has been read: there is no
    growing preview while a Parquet file loads yet.
  - A second timestamp column is listed as "not loaded": pick it as the
    time column to plot against it.

  Assumptions you can veto:
  - The time axis is the **first timestamp column, wherever it sits**, not
    necessarily the first column. A typed timestamp leaves no doubt about
    what it is.
  - If the file has no timestamp column, the CSV rule applies to its first
    column: numbers that never go backwards and do advance become the
    axis. Anything else is plotted against a generated row index, flagged
    low-confidence. Epoch numbers (e.g. an `int64` of milliseconds) are
    not yet read as dates; that is a later M7 item.
  - A timestamp whose timezone name Glyde does not recognize is shown in
    UTC (the stored instant is still exact), with a warning in the log.
- **The state lanes now line up with the plot above them and move with it
  (milestone M6, time alignment — the last M6 item).** The plot and the
  on/off, text-state and event lanes now share one time axis. Pan, zoom,
  box-zoom, "Fit to data", double-click or jumping to an anomaly in the
  plot moves every lane with it, and zooming or panning a lane moves the
  plot. Each lane is drawn exactly as wide as the plot's drawing area and
  starts where it starts, so a band sits right under the samples of the
  same moment. The lanes are also stacked so you can always see them: the
  plot now leaves room for them at the bottom of the window. Before, a
  file with numbers *and* flags could push the lanes off the bottom edge.
  To try it: open a file with a numeric column and a flag column, zoom
  into the plot, and check that the flag lane shows the same span and its
  changes line up with the plot below the same timestamps. Assumptions
  you can veto:
  - The lanes take at most **half the window**. When there are more lanes
    than fit, they scroll (scroll vertically over them; scrolling
    sideways or dragging still pans).
  - A fit (opening a file, double-click, "Fit to data") now shows the
    data **edge to edge**, with no blank margin left and right of the
    first and last sample, so the plot and the lanes fit to exactly the
    same span. The plot used to leave a 5% margin on each side after a
    double-click or on opening.
  - The plot keeps a strip one row tall under it for the cursor readout,
    so the lanes no longer jump when you hover the plot.
- **Nothing in the state timeline can hide any more, and you can zoom into it
  (milestone M6, collapse rule).** The on/off, text-state and event lanes
  under the plot used to be fixed pictures of the whole file. When many
  short states fell into the same spot on screen, the last one drawn
  covered the others, so a brief state could look like it never happened.
  Now each lane is drawn one screen column at a time. A column that holds
  two or more different states, or two or more events, is drawn in
  **orange**. Hover it and the tooltip says so, e.g. "several states here —
  zoom in to see them" or "5 events here — zoom in to separate them".
  **Hold Ctrl (⌘ on a Mac) and scroll over a lane, or pinch on a trackpad,
  to zoom; drag to pan**: all the lanes move together,
  and the orange columns split into their individual states and events as
  you zoom in. **Double-click** a lane to see the whole file again. On a
  very dense column (thousands of changes), zooming in rebuilds that lane
  for what is on screen in the background, so the exact states appear a
  moment after you stop zooming. To try it: open a file with a flag that
  flips thousands of times, check that the lane is orange where it flips
  fast, then zoom into the orange part until it splits into blue and gray
  bands. Assumptions you can veto:
  - The lanes zoom with each other — and, since the time-alignment entry
    above, with the plot too.
  - A "column" is one screen point wide (on a Retina display, two physical
    pixels).
  - The right-most column also covers the very last instant on screen. If
    a state changes exactly there, that column is orange even though the
    change is only at its edge.
  - When a lane is drawn from its whole-file summary, an event is placed
    at the middle of its summary cell, which can be up to half a cell off.
    This only happens while a zoomed-in rebuild is still running.

- **A channel picker for files with many channels.** The list of channels
  in the top-right corner of the time view used to grow past the edge of
  the plot, so with many channels some could not be reached, and showing a
  single channel meant clicking every other one off. It is now a small box
  that shows four channels at a time and scrolls through the rest. It
  looks and works like before: each channel has a dot in its plot color,
  filled while the channel is shown, and clicking the row shows or hides
  it. New: **All** and **None** buttons, a "3 of 32 shown" count, and
  **Alt+click** (Option+click on a Mac) on a channel to show only that
  one; Alt+click it again to show them all. Hover a row to see its full
  name if it is cut off.

  **The PSD view uses the same picker, and the same choice.** The PSD
  view's list of series, which had the same problems, is now the same box
  in the same corner. Hiding a channel in either view hides it in both, so
  "show only this channel" is one click for the whole window. In **Stacked**
  mode, a hidden channel's plot is removed, and each remaining plot shows
  its channel's name and color above it, where its one-line legend used to
  be. Hiding a series never throws away its computed spectrum: show it again
  and it is back without pressing "Compute PSD".

  **Faster with hidden channels, especially on files stored on disk.** A
  hidden channel now costs nothing to draw. Before, Glyde still computed
  every hidden channel on every frame and only then left it out. On a file
  too large for memory this meant reading every hidden channel from disk on
  every frame, so hiding channels did not help at all. Measured on a 32-channel
  file stored on disk with one channel shown: about 0.4 ms per frame
  instead of about 11 ms.

  **Clicks in the picker no longer recompute every channel.** While you
  are not panning or zooming, Glyde now remembers what it computed for each
  channel and reuses it. Showing a channel again computes only that channel,
  and hiding one computes nothing. Before, every click recomputed every shown
  channel, which on a large file meant reading each one from disk again.
  What you see is exactly the same; Glyde just does not redo the same work.
  Measured with 32 channels shown, on a file whose data the computer already
  had in memory: a click went from about 11 ms to about 8 ms; drawing the
  32 channels, the larger part of what remained, got faster too (see
  "Plots draw faster" below). The gain is larger when the data has to be read from disk again. Panning
  and zooming still recompute every shown channel, as before.

  **The window never freezes while a large file's plot is read from
  disk.** For a file too large for memory, the plot is now computed in the
  background instead of inside the screen refresh. Panning, zooming and
  clicking stay smooth even when the disk is slow. While the new picture is
  on its way, the plot keeps showing the previous one, at its true
  positions, with **"Updating…"** in its top-left corner. That note
  disappears when every channel is up to date. If you pan for a long time,
  the plot keeps catching up as you go rather than waiting for you to stop.
  Files that fit in memory are computed as before: that takes well under a
  millisecond, and doing it in the background would only add a visible
  delay.

  **Assumptions made (please veto by testing the app):**
  - The values row under the plot (shown while the mouse is over it) and
    **Fit to data** now cover only the shown channels. Before, they covered
    hidden channels too.
  - On a file stored on disk, the plot can briefly show the previous
    picture (marked "Updating…") instead of making the window wait. Values
    under the cursor are always read exactly, never from that picture.
  - The time view and the PSD view share one choice of channels; they
    cannot show different channels. "Compute PSD" still computes every
    series, shown or not, as before.
  - Your choice of channels is kept while a file finishes loading. It resets
    to "all shown" when the list of channels changes: when you open a
    different file, or after a correction that changes the columns, such as
    a different delimiter. A new file with exactly the same channel names
    keeps the choice.
- **The file's encoding can now be corrected in one click.** When Glyde is
  unsure how a file's text is encoded (the bar then says "encoding: …
  (low confidence)"), a "Correct…" dropdown next to it offers UTF-8,
  UTF-16 LE, UTF-16 BE and Windows-1252 / Latin-1. Picking one re-reads the
  file with it, so accented letters or symbols that came out garbled are
  read correctly, and a UTF-16 file Glyde could not recognise becomes
  readable. Your pick is always obeyed, even if the file starts with a
  marker (a "byte-order mark") that says otherwise. This was the last field
  of the inference bar without a one-click correction.

  **Assumptions made (please veto by testing the app):**
  - Like the delimiter and decimal separator, the dropdown only appears
    when the encoding is low confidence. A file Glyde confidently read as
    UTF-8 offers no encoding choice.
  - Changing the encoding forgets a time column you picked by hand, since
    re-reading the text can change how the columns split (same as changing
    the delimiter).
- **[Sort] now works on files too large for memory.** When a file's
  timestamps run out of order, clicking **Sort** in the inference bar used
  to work only for files Glyde could hold in memory; for bigger files the
  bar said sorting was unavailable. Now every file can be sorted: a big one
  is sorted on disk, in pieces, with the same result as for a small file
  (rows with equal timestamps keep their original order) and without using
  more memory as the file grows. It takes extra time after the file is
  read, and it needs free disk space for about two copies of the file's
  cache while it runs. Glyde checks that space before starting and refuses
  with a clear message if it is not there.
- **Opening another file, or correcting something, while a big file is
  still loading now stops the old load right away.** It used to keep reading
  the old file to the end in the background (and, for a file too big for
  memory, keep writing its disk cache), only for the result to be thrown
  away — on a multi-GB file that doubled the disk activity and the disk
  space used. Now the old load stops within a few thousand rows and its
  cache files are deleted.

  **Assumption made (please veto by testing the app):** choosing File → Open
  stops the current load as soon as the file dialog opens, even if you then
  cancel the dialog. This was already the case for what you see (the old
  load's results were ignored from that moment); now the old load also
  stops working in the background.
- **You can pick the time column while a file is still loading.** The
  "time column" picker (and, if Glyde generated a row index, the notice
  saying why) now appears above the growing plot as soon as the first part
  of the file is read, so a wrong time column can be fixed without waiting
  minutes for a big file to finish. Picking a column stops the current load
  and reopens the file with your choice. For a file that fits in memory the
  picker says "(from the rows read so far; may change while the file
  loads)": a column that looks like time at first can still turn out not to
  be one further down. For a file too big for memory the choice is already
  final, because Glyde scans the whole file before showing anything.
- **Text state columns (like `idle` / `running` / `fault`) now show as labeled
  colored bands under the plot, one lane per column.** Each run of the same
  value is one band; the same state always gets the same color. If the band
  is wide enough, its name is printed inside it; if not, hover over it to
  read the name. A state that lasts less than a pixel (for example the very
  last sample of the file) is still drawn as a thin sliver you can hover,
  never hidden. Nothing is cleaned up: `Run`, `run` and `run ` are three
  different states, and an empty cell is a state called "". When a column
  changes state so often that individual bands would be unreadable, the lane
  switches to a compact view where any stretch holding several different
  states is drawn as one orange block (and says so) rather than hiding some
  of them.

  **Assumptions made (please veto by testing the app):**
  - Colors are derived from the label text, so a state keeps its color from
    file to file; two states could occasionally look alike.
  - In the compact view the hover text names up to 256 distinct states;
    beyond that, a single-state stretch says "label not retained".
  - These lanes are still whole-file and do not pan/zoom with the plot above
    (same as the on/off lanes); the "multiple states" glyph that expands on
    zoom and axis sharing are the remaining state-timeline items.

- **Event markers in the state timeline (milestone M6).** A text column that
  is mostly empty (like the `marker` column of corpus case 49: `event_a`,
  `event_b` on otherwise blank rows) is now drawn as thin vertical ticks on
  its own lane under the time plot, one tick per non-empty cell, at that
  row's timestamp. Ticks are never thinned out: a file with more events than
  fit individually switches to a fixed-size overview where every event still
  gets a tick, shown in orange when several events share a spot. Labels are
  not shown yet, and the lane does not pan/zoom with the plot above (same
  limit as the on/off lanes).

  **Glyde decides for you whether a text column is events or states, and
  says so.** Above every text lane a line reads, for example, "Drawn as
  events (inferred: 2 of 9 rows have text)", with a button to show the same
  column the other way ("Show as state bands" / "Show as events") in one
  click. Each text column is drawn once, never both ways at the same time.

  **Assumptions made (please veto by testing the app):**
  - A text column is inferred to be events when it has at least one
    non-empty cell and at most half of its cells are non-empty; otherwise it
    is inferred to be states.
  - Your choice of view for a column is remembered until you quit Glyde, not
    saved between sessions.
- **Power spectral density (PSD) view — milestone M5.** Under the time plot
  there is now a resizable panel with the spectrum of every numeric series,
  computed with Welch's method on the **raw samples** (never on the
  decimated plot data). **It is computed only when you press "Compute
  PSD"**, on the interval the time plot shows at that moment: zoom or
  box-select the stretch you want first, or use "Fit to data" for the whole
  signal. Scrolling or zooming afterwards never starts a computation (on a
  big file, or one Glyde had to cache on disk, every PSD reads every
  selected sample, so it is your call); the PSD on screen stays, with a note
  when it no longer matches the view or the settings. A **Cancel** button
  stops a computation in progress. The work happens in the background, so
  the window never freezes. (docs/SPEC.md §3.2, §3.3, §4.2.)
  - **Overlay / Stacked**: all spectra on one plot, or one plot per series;
    every plot shares the same frequency axis (pan or zoom one, they all
    follow). Each spectrum uses its series' color from the time plot.
  - **Log frequency / Log power**: independent log/linear toggles for both
    axes. Bins that have no logarithm (0 Hz, zero power) are simply not drawn
    on a log axis — never replaced by an invented value.
  - **"Computed on" line** under the toolbar, always: number of samples,
    number of averaged windows, window type and length, overlap, Δf and the
    sampling rate, e.g. *"Computed on 20,000 samples · 38 windows · Hann,
    1,024 samples, 50% overlap · Δf = 0.9766 Hz · sampling rate 1000 Hz"*.
  - **PSD settings** (collapsed by default, never needed for a correct first
    result): window (Hann / Hamming / Rectangular), segment length (Auto or
    256 … 65,536) and overlap (0 / 25 / 50 / 75 %), plus a "Defaults" button.
    Changing one marks the PSD as out of date; press "Compute PSD" again.
  - **Data with gaps** (bursts separated by long pauses): the PSD is computed
    per burst — no analysis window ever crosses a gap — and averaged,
    weighted by burst length. The line says *"averaged over N segments (no
    window crosses a gap)"*, and bursts too short for one window are listed
    as excluded with their sample count. If no burst is long enough, the
    panel says so and why instead of drawing anything.
  - **Irregular timestamps** (event logs): no PSD, and an explanation —
    *"PSD requires uniform sampling; this series has irregular timestamps.
    Glyde does not resample it to fake a uniform rate."* If the file has a
    uniformly sampled stretch of at least 256 samples, a button **"Analyze
    the largest uniform stretch"** moves the time view onto it, which makes
    it the interval "Compute PSD" will analyze.
  - **Timestamps out of order**: no PSD, with a pointer to the inference
    bar's [Sort].
  - **Missing values (NaN / empty cells)**: windows that would contain one
    are skipped, never filled in, and the panel says how many missing samples
    each series had in the selection.
  - **A hard memory limit**: a PSD never uses more than **256 MB** (or Glyde's
    whole memory budget on a machine where that is smaller), whatever the
    length of the selection, the number of gaps in it, or the number of
    series. The samples are read in small chunks, one analysis window at a
    time; Glyde works out the peak memory *before* starting and computes as
    many series at once as fit under the limit. It also checks in advance
    what *can* fit: in PSD settings, segment lengths that would go over the
    limit for this file's number of series are greyed out (hover to see how
    much they would need); if "Auto"'s usual length would not fit, a shorter
    one is used and the panel says so; if not even the shortest fits (a file
    with a huge number of series), "Compute PSD" is disabled with the reason.
    **Reaching the limit never closes the app**: should a running computation
    still be about to go over it, or should the system refuse memory, that
    one computation stops with a message (*"The PSD was stopped because…"*)
    and everything else keeps working. For the same reason, the FFT tables
    the PSD needs for every standard segment length (256 … 65,536) are
    prepared once in the background when Glyde starts (about 2 MB, a few
    milliseconds): a PSD then never has to ask the FFT library for memory.
    Only a selection shorter than one segment (which uses a window of its own,
    unusual length) has its table prepared on demand, after checking that the
    memory is available — and all series of that PSD share it. A line under the plot shows the memory used against
    the limit, e.g. *"Memory: at most 23.0 MB of the 256.0 MB PSD limit (4
    series at a time)"*. A test measures every byte actually allocated and
    checks it never exceeds that estimate. A 10-million-sample PSD takes
    about 0.3 s on an Apple Silicon laptop (budget: 1 s, enforced by the
    `welch` benchmark).

  What to try (the M5 maintainer test): open a signal with known frequency
  content, press "Compute PSD" and check the peak lands where physics says;
  box-select a sub-interval, press it again and check it is computed for
  that interval only; scroll around and check nothing recomputes on its
  own; open a file with bursts
  separated by gaps and look for "averaged over N segments"; open an
  irregular event log (e.g. corpus case 39) and read the explanation; toggle
  both log axes.

  **Assumptions made (please veto by testing the app):**
  - **The selection is the time view's visible interval** at the moment you
    press "Compute PSD", not a separate selection tool. SPEC §4.2 says
    "selection in the time view drives the PSD view" without saying how a
    selection is made; reusing zoom/box-select avoids adding a new
    interaction. Computing only on request (instead of following the view
    live) was your call.
  - **The PSD memory limit is 256 MB** (capped by the global budget,
    `min(25% RAM, 4 GB)`). Generous for any realistic number of series at
    the largest window, small next to the global budget.
  - **Log power is on by default, log frequency off.** Power usually spans
    many orders of magnitude, so a linear power axis shows only the biggest
    peak.
  - **Auto segment length for data with gaps** uses the longest burst in the
    selection (largest power of two ≤ its length / 8, clamped to 256 …
    65,536), so the longest burst always holds several windows. For uniform
    data it is the whole selection, exactly as SPEC §3.2 says.
  - **Gaps and uniformity are judged on the selection itself**, with the
    same rules as the inference bar (gap = Δt > 10 × median Δt; uniform =
    jitter ≤ 1 %). So selecting a clean stretch of an otherwise irregular
    file gives you its PSD.
  - **"Largest uniform stretch"** means the longest gap-free run of the whole
    file that is itself uniform and has at least 256 samples (one minimum
    window). A file that is jittery throughout, with no gaps, has none.
  - **Missing values split windows** as described above (each remaining
    window counts equally), rather than making the whole PSD unavailable.
  - **A file whose time axis is a plain number (not a timestamp)** shows
    frequency in "cycles per index unit", never relabeled as Hz.
  - **At least 2 samples** are needed for a PSD; a uniform selection
    shorter than one window is analyzed as one shorter window (as before).
- **Files with no time column now open and plot every column, against a row
  index Glyde generates — and you can pick the time column yourself.** A file
  of plain signals (say `ax,ay,az`, no timestamps) used to be read as if its
  first column were the time: the other channels were drawn against the
  *values* of `ax`, and `ax` itself disappeared from the plot. Now Glyde looks
  at the first column: if it is numbers that go backwards at some point (or
  are the same number on every row), it is a signal, not a time axis. Glyde
  then numbers the rows 0, 1, 2, … , plots **every** column — the first one
  included — against that index, opens the inference bar and says so in
  plain words: *"No time column detected: "ax" goes backwards at row 1, so it
  is plotted as a signal. Glyde generated a row index (0 … 7) and plots every
  column against it. If one of the columns is the time, pick it under "time
  column"."* The "time column" field of the inference bar is now a dropdown,
  always available: choose any column of the file as the time axis, or
  "Row index (generated)". (docs/SPEC.md §2.1 "Files without a time column",
  §1.2; new torture-corpus case 59.)

  What to try: open a CSV of plain signals (every channel should appear, the
  x axis should run 0 … rows−1, and the yellow notice should explain why);
  then open a normal file and use the dropdown to switch to another column
  or to the row index — the plot re-indexes immediately.

  **Assumptions made (please veto by testing the app):**
  - **Only numeric first columns are judged by their order.** A column of
    dates and times (`2026-01-01T00:00:00Z`, `01/02/2026 10:00:00`, …) is
    always the time axis even if a row is out of order — as before, you get
    "timestamps not monotonic — [Sort] / [Keep as-is]". A *numeric* column
    (plain numbers, epoch seconds/ms/µs/ns, Excel serial dates, LabVIEW time)
    looks exactly like a signal, so its order is what decides: one step
    backwards is enough to call it a signal. Consequence: an epoch-time
    column with a clock that jumps back once (e.g. a logger resyncing its
    clock) is now treated as "no time column". You'll see the notice, and
    one click in the dropdown makes it the time axis again — then [Sort]
    is offered as usual.
  - **Repeated values do not disqualify a time column** (a duplicate
    timestamp is not a step backwards — it is flagged as before). A column
    with the same value on every row does.
  - **A "staircase" first column is a signal, not a time axis**: a column
    that never goes back but changes value on fewer than half of its rows —
    typically an operating-point or test-step number (`OP` = 1, 1, 1, …, 2,
    2, 2, …) — would stack every sample of one step on the same x. Glyde now
    plots it as a signal against the row index and says *"OP" changes value
    on only 73 of N rows*. The 50% threshold is an assumption, not a SPEC
    number. Consequence: a whole-second timestamp on data logged faster than
    1 Hz (e.g. 10 rows per second) is now treated as "no time column" — one
    click in the dropdown makes it the time axis again.
  - **A first column that is a steadily increasing *signal*** (a counter, a
    cumulative energy reading) cannot be told apart from a time axis and is
    still taken as one. That is exactly why the dropdown is always offered,
    unlike the other corrections, which only appear when Glyde is unsure.
  - **The generated index counts the rows that were kept**: if Glyde skipped
    a malformed row, the rows after it are not shifted by one. Its numbers
    have no unit — they are not seconds — so nothing on screen should be
    read as a duration.
  - **A column you pick yourself is never overruled** for running backwards;
    you get the usual "not monotonic — [Sort]" instead (this now also works
    for a plain-number time column). A column you pick that is neither
    numbers nor dates cannot be a time axis: Glyde falls back to the row
    index and tells you why.
  - **Picking a time column forgets** a timestamp-format swap or a [Sort]
    you applied to the previous time column (they belonged to it), and
    changing the delimiter forgets a picked time column (the columns are
    different afterwards).
  - **A file whose time column Glyde cannot read at all** (corpus case 58)
    still opens against the row index, but that column is now shown as a
    text series instead of being dropped from view.
  - **A single-column file of numbers** now opens (one signal against the
    row index) instead of being refused; a single column of timestamps, or
    of text, is still refused, since there is nothing to plot — the text
    case is almost always a wrong delimiter.
  - The time column is still searched for in the first column only; a time
    column elsewhere in the file needs one click in the dropdown.

- **A `true`/`false` column now shows up as a strip of colored on/off bands
  under the plot, instead of being silently left out.** Boolean columns
  (however they're spelled in the source file — `true`/`false`, `0`/`1`,
  `TRUE`/`FALSE`) have always been read and classified correctly, but until
  now nothing actually drew them: they simply didn't appear anywhere. Open a
  file with a boolean column and you'll now see a labeled lane with a blue
  band wherever the value is `true` and a gray band wherever it's `false`.
  When state changes are too dense to draw individually, an amber band marks
  intervals containing both states; the number of drawing objects stays
  bounded even for a very large file. This is
  the first piece of `docs/ROADMAP.md`'s state-timeline milestone (M6);
  string/categorical columns, single-sample event markers, and sharing this
  lane's pan/zoom with the plot above it are still to come.

  **Assumptions made:**
  - Each boolean lane is its own small, fixed view of the *whole* file — it
    shows exact bands for ordinary files and a mixed-state overview for very
    dense files. It does not (yet) pan or zoom together with the
    time-domain plot above it. Expanding the overview and wiring the two
    views together are separate, already-planned roadmap items.
  - A run of the same value that reaches the very end of the file is drawn
    extending to the right edge of the lane. Glyde only actually knows the
    value as of the last sample in that run — whether it keeps holding
    afterward is genuinely unknown — so this is a drawing choice for
    visibility, not a claim about data past what was read.

- **When Glyde drops a row while opening a file, you can now see exactly
  which rows and why, right in the inference bar.** Until now, only a bare
  "N rows skipped" count appeared next to the plot, with no way to look
  closer. That count has moved into the inference bar and gained a
  "— view details" section: expand it to see each skipped row's line number
  and the reason (the wrong number of fields, or a line that could not be
  read at all — for example a truncated last line). Nothing changes for a
  clean file — the section only appears once at least one row was actually
  skipped — and it stays visible even while the rest of the inference bar is
  collapsed, exactly like the count it replaces, so it is never hidden behind
  an extra click. (docs/ROADMAP.md M4, docs/SPEC.md §1.3)

  **Assumptions made:**
  - **The detail list is capped at 50 rows**, even though the count itself
    stays exact no matter how many rows were skipped. A file with, say, 5,000
    ragged rows would otherwise ask "view details" to hold an unbounded list
    in memory — the same RAM-budget caution that already applies to the rest
    of ingestion. Past the cap, the list ends with "…and N more" rather than
    silently stopping without saying so.
  - **Line numbers are 1-based physical lines from the top of the file,
    including the header row** — matching a text editor even when a quoted
    CSV field spans multiple lines, not Glyde's 0-based record index.

- **The inference bar now tells you when a file's timestamps run out of
  order, offers to fix it with one click, and always states whether your
  timezone was honored or assumed.** Until now, a file with rows out of time
  order (a logging hiccup, a merged export, a clock adjustment) opened and
  plotted silently — the anomaly was only ever visible in the log. The bar
  now shows *"timestamps not monotonic (N rows) — [Sort] [Keep as-is]"**
  whenever this applies; clicking **Sort** re-opens the file with every
  column reordered by ascending timestamp (rows with equal timestamps keep
  their original relative order, as SPEC §2.1 requires), and clicking
  **Keep as-is** leaves the file exactly as it was
  read, which is also what happens if you never click either button. The bar
  also shows a **timezone** field: `"timezone: +02:00 (honored)"` for an
  explicit offset, `"timezone: UTC (implicit)"` for Unix/LabVIEW epoch
  counters, and `"timezone: naive local time"` for dates with no timezone
  (including Excel serial dates). Files too large for memory can be sorted
  too (see the "[Sort] now works on files too large for memory" entry).
  (docs/ROADMAP.md M4)

  The in-memory correction permutes columns in place, including string
  columns, instead of allocating a full second copy of each column.

  **Assumptions made:** (1) superseded — sorting was first offered only
  for files that fit in memory; it now works for every file. (2) the
  timezone field is a one-line, whole-column summary taken from the file's
  first row; a file whose offset genuinely changes partway through (e.g. a
  DST transition mid-file) is already handled correctly *per sample* on the
  plot's own time axis and cursor readout — this field is only the
  inference bar's short summary, not a claim that every row shares one
  offset. (3) "Keep as-is" is a real, always-present button, not a dismiss
  action with hidden state — clicking it changes nothing on purpose, since
  "not reordering" is already what happens without it; it exists so the
  choice SPEC §2.1 names is visibly offered, not only implied by the absence
  of a Sort click.

- **A file too large to fit in memory now tells you that is what is
  happening, while it happens.** When you open a file whose data would not
  fit in the memory budget, Glyde streams it to disk instead of holding it in
  memory. That is a deliberate decision, and it has two consequences you can
  see: the open takes noticeably longer, and the plot that fills in while it
  loads stops growing before the file is finished. Until now, neither was
  explained anywhere you would look — only in the log — so a big file just
  looked like Glyde struggling. The line next to the loading spinner now
  reads: *"Indexing … 40000 rows so far. This file is too large to hold in
  memory, so Glyde is streaming it to disk — expect a slower open, and a
  preview that stops growing before the complete plot appears."* It appears
  only for files that actually take that path, and only while they are
  loading; once the file is open, it goes away.

  **Assumption made:** this is a transient status next to the progress
  readout, not a new row in the inference bar. The inference bar's field list
  is fixed by `docs/SPEC.md` §1.2 and is about *inference* — a storage choice
  is not something Glyde guessed, so it does not belong there. A file that is
  refused outright (no cache directory available at all) still shows only the
  generic error message; making that one better is a separate, smaller
  question.

- **You can now correct the delimiter, decimal separator, or an ambiguous
  day/month date reading directly in the inference bar, and the plot
  re-indexes immediately — but only when Glyde is actually unsure.** The
  inference bar (the "Inference — N samples, ..." strip above the plot)
  already told you what Glyde inferred; it now lets you fix it when it's
  genuinely uncertain. A "Correct…" dropdown appears next to the delimiter
  or decimal separator field *only* when that specific field is flagged low
  confidence; a clean, unambiguous file (the common case) shows plain labels
  and nothing to click, on purpose — there is nothing to correct, and a
  control sitting next to an already-correct value would only invite
  breaking something that already works. The delimiter dropdown also never
  offers "whitespace" as a choice: unlike every other delimiter, picking it
  wrong doesn't fail predictably, so it isn't offered as a one-click option.
  When the timestamp format is the genuinely ambiguous `DD/MM`/`MM/DD` case
  (SPEC §2.1's "no field greater than 12 anywhere in the column"), a "Swap to
  MM/DD" or "Swap to DD/MM" button appears next to it instead — SPEC §2.1's
  own one-click-swap wording, and, same as the other two, only when the read
  is genuinely ambiguous, not merely because the format happens to be
  day/month-shaped. A correction is never treated as a guess: it's reported
  at full confidence and stays applied if you correct a second field on the
  same file (corrections accumulate); opening a different file starts from a
  clean slate.

  Correcting a field re-opens the same file path with different content —
  same path, size, and modification time as before, but a different plot —
  which used to confuse the plot's zoomed-out overview cache: it keys a
  cached overview by path/size/modification-time only, on the assumption
  that an unchanged file always parses the same way. That assumption is now
  false the moment a correction exists, and the mismatch could surface as
  wrong data on the plot after a correction, or a crash. The cache is now
  also keyed by which correction produced the data, so a corrected re-open
  always gets its own overview instead of a stale one from before the
  correction (or vice versa on a later un-corrected reopen).

  **Assumption made:** encoding and time-column corrections are not covered
  by this change — only the three fields this roadmap item's own maintainer
  test names (delimiter, decimal separator, day/month swap). Correcting the
  timestamp format to an arbitrary format (not just the day/month swap) is
  also not covered. All three are filed as a follow-up rather
  than folded into this change, since two of them raise their own design
  questions (how to pick an encoding, how to pick a different time-index
  column) rather than being mechanical.

- **PSD (Welch) math now exists in the engine, but nothing in the app calls it
  yet — this entry changes nothing you can see or click.** `docs/ROADMAP.md`
  M5's "Window functions", "Detrend", and "Welch core" items:
  `glyde-core::dsp::welch::{welch, welch_segmented}` compute a proper
  one-sided power spectral density — Hann/Hamming/rectangular windows with
  correct power normalization, per-segment mean removal, Welch's
  overlapping-segment average, one-sided ×2 scaling that never doubles DC or
  Nyquist — in place of the `todo!()` placeholders they were. It is locked by
  the eight Welch golden tests written back in M1: a known sinusoid's power
  lands at the exact frequency bin with the textbook value, Parseval's
  theorem recovers a noise signal's true variance, a large DC offset's
  spectral leakage disappears once detrended, two simultaneous tones resolve
  independently at their correct relative levels, differently-shaped windows
  report the same total power for the same signal, an averaged-segment PSD
  never lets an analysis window cross a physical gap between segments, and
  PSD is bit-identical whether it's handed a full-file slice or an
  independently copied selection — never read from a decimated view. All
  eight are un-ignored and passing for the first time.

  **Assumptions made:**
  1. `welch`/`welch_segmented` load their entire input into the FFT buffer;
     neither streams nor checks the memory budget yet. That's a separate
     roadmap item (M5 "Streaming Welch"), tracked by the still-stubbed
     `welch` benchmark, and is why nothing in the app reaches this code —
     that wiring is the M5 "PSD view" item, still to come.
  2. Hann and Hamming use the standard *symmetric* form (the one textbooks
     use for analyzing a fixed-length segment), not the *periodic* form used
     for FIR filter design. `docs/SPEC.md` §3.2 doesn't say which; symmetric
     is the conventional default for this use.

### Fixed
- **A release can no longer be published from untested code, and it now
  ships in the formats people expect.** Pushing a version tag used to build
  bare binaries and publish them straight away, without running any test.
  Now the release first runs the full test suite (formatting, lint, every
  test, the performance budgets, the license check) and publishes nothing
  unless all of it passes. It then builds what the spec asks for: a `.dmg`
  for macOS (drag Glyde to Applications), an installer and a portable `.exe`
  for Windows, and an AppImage and a `.tar.gz` for Linux, each checked
  against the 50 MB size limit. The release page starts with the steps to
  open an unsigned build the first time on macOS and Windows, and with the
  reminder to run the 10-file smoke ritual before announcing. Running the
  release workflow by hand (without a tag) is a dry run: it builds and keeps
  the packages as downloads of that run, and publishes nothing.

  **Assumptions made (please veto):**
  - The app icon is a placeholder (a white wave on blue), only used by the
    Linux AppImage, which requires one. Replace
    `packaging/linux/glyde.png` with the real icon when there is one.
  - Builds stay unsigned. Signing needs your Apple Developer account and a
    Windows certificate (SPEC §7); it remains a blocker before going public.
- **The scroll/zoom smoothness check now measures what it claims, including
  for files too big for memory.** The automatic check that keeps
  panning and zooming under SPEC §5's frame budget (≤ 100 ms) used to draw a
  view only about one second wide, so it measured almost nothing, and it was
  not even run by the automatic checks on every change. It now measures the
  whole file on screen and a pan across it, for normal files and for a file
  streamed from disk, and runs on every change. Measured on an Apple M1-class
  Mac with 8 million samples: about 0.6 ms per frame for every case, the
  disk-streamed file included, now that it has its own on-disk overview; before that it took 15.7 ms with the whole file on screen.
- **The last on/off state of a file is now visible.** If a true/false
  column ended with a single sample in a new state (say `on, on, off`), that
  final `off` was never drawn. It now shows as a thin sliver at the right
  edge. Also, on columns that switch so often that the lane shows the
  compact orange view, each switch is now drawn where it happened instead
  of up to one block (about 1/2000 of the width) too early.
- **Opening a large file no longer fills your disk.** A file too big to hold in
  memory is first copied to a cache on disk, and every earlier version left
  that copy behind for good, about the file's own size each time. Two opens
  of a 3.2 GB CSV left 6 GB behind, and an interrupted open left a few more.
  Now:
  - the cached copy is deleted as soon as you close the file, open another
    one, or reopen it (for example after a correction in the inference bar),
    so a large file only ever takes up one copy on disk;
  - an open that fails or is cut short cleans up what it had written so far;
  - if Glyde crashes or is force-quit, its leftovers are deleted the next time
    it starts (or the next time it opens a large file), and so are the leftovers
    of every earlier version;
  - before caching a file, Glyde checks that the disk has room for it plus
    1 GB to spare. If not, the file is not opened and you see why: *"This file
    is too large to hold in memory, so Glyde has to cache it on disk first.
    That needs about 4.1 GB free on the disk holding … (3.1 GB for the cache
    plus 1.0 GB left free for your system), but only 1.2 GB is free. Free up
    some disk space, then open the file again."*

  What to try: open a file large enough to be cached (the loading line says
  so), and check the size of `~/Library/Caches/com.glyde.Glyde/index/` on
  macOS (`%LOCALAPPDATA%\glyde\Glyde\cache\index` on Windows,
  `~/.cache/glyde/index` on Linux). While the file is open there is one
  `spill/<…>` folder about its size, and a few seconds after you open another
  file it is gone. The first start of this version also deletes the loose
  `.glysp` files earlier versions left there; the log says how much space
  came back.

  **Assumptions made (please veto by testing the app):**
  - **Cached copies are deleted on close, not kept for a faster reopen.** The
    issue left this to you: "delete on close" or "keep for reuse once reopening
    reads it". Nothing reads the copy back today, so keeping
    it would cost disk space and save no time. If reopening makes reuse worth it,
    that change needs to settle how much to keep.
  - **Spare space is 1 GB, and the size estimate assumes numeric columns.**
    Text columns take more space than the estimate allows for; the 1 GB is
    what absorbs that. If a file with a lot of text still fills the disk while
    it is being cached, the open fails with "No space left on device" and the
    partial copy is deleted at once, so the space comes back.
  - **When the free space cannot be measured** (an unusual disk setup), Glyde
    caches the file anyway rather than refusing a file that may well fit, and
    says so in the log.
  - **The minimum Rust version for building Glyde is now 1.89** (it was 1.82),
    for the file locks that tell a crashed session's leftovers apart from
    files another running Glyde is using. The app is unchanged for users: CI
    and releases already build with the latest stable Rust.

- **A file whose time column Glyde cannot read now opens anyway, plotted
  against row numbers, and says so.** Until now, a first column that was
  neither a timestamp Glyde recognizes nor a plain number took the entire file
  down: no plot, no inference bar, nothing to correct from — just an error
  message. That is the worst possible outcome for a file that may be perfectly
  good apart from one column, and `docs/SPEC.md` §1.3 is explicit that
  malformed data must never abort a load. Such a file now opens with the plot's
  horizontal axis running 0, 1, 2, … over the rows in file order, and the
  inference bar opens expanded with "time column" and "timestamp format" both
  marked low confidence, so the substitution is never mistaken for a confident
  reading of your timestamps. Every row is kept and no sample value is touched
  — only the horizontal axis changes. The log records which value defeated the
  reader and how many rows were affected. Added to the torture corpus as case
  58 (`01-Jan-2026 00:00:00`, a real export format outside Glyde's v1 list).

  **Assumption made:** the decision is taken per column, not per row — a
  column that is numeric except for a single `N/A` cell is treated as
  unreadable in its entirety rather than dropping that one row. That is
  deliberate: silently deleting a row from a file you believe is complete is a
  worse failure than plotting against row numbers, and every row survives
  either way. The narrower behaviour (keep real timestamps, skip and count
  just the unreadable rows, as `docs/SPEC.md` §1.3 does for ragged rows) is a
  strictly better outcome where it applies and is worth a follow-up issue; it
  needs its own call on how many bad rows are too many before the column is
  demoted, so it is not decided here.

- **CSV files whose time column is written as `2026-01-01 00:00:00` (a space
  between date and time, no `T`) now open.** This is one of the most common
  timestamp shapes in real-world exports — SQL dumps, `pandas.to_csv()`
  defaults, many dataloggers — and `docs/SPEC.md` §2.1 lists it as a format
  Glyde must support at minimum, but it was never actually implemented: such
  a file failed to open at all, with no plot and nothing to correct.
  Fractional seconds (`2026-01-01 00:00:00.123`), and fractions finer than a
  nanosecond, are supported exactly like Glyde's other timestamp formats.
  Added to the torture corpus as case 57 (`docs/QUALITY.md` §1's growth rule
  for `file-wont-open` bugs) so this stays fixed.

  **Assumption made:** this closes the "format is missing" half of the
  problem. The other half — what should happen when a time column matches *no*
  known timestamp format at all — is a separate, still-open product
  decision (today such a column still fails the whole load rather than
  degrading gracefully, per `docs/SPEC.md` §1.3); filed as its own
  `blocking-decision` issue rather than decided here.

### Changed
- **Plots draw faster, especially with many channels.** When a time
  view shows more data than it has pixels, each channel is drawn as one
  thin vertical bar per pixel column. Each of those bars used to be a
  separate drawing object, which was expensive with many channels. Glyde
  now prepares all of a channel's bars at once, ready for the screen. The
  picture is exactly the same: same bars, same positions, same colors and
  thickness, down to every triangle sent to the graphics card, on normal
  and high-density (Retina) screens alike. A test checks this bar by bar.
  A second new test checks, pixel by pixel, on a standard and on a Retina
  display, that a bar shorter than a pixel (a slowly changing signal)
  still shows: an intermediate version of this change lost them on Retina
  displays, leaving gaps in the line. Measured on this machine, including
  the step that prepares the picture for the screen: a 32-channel full view
  went from about 15.4 ms to about 10.0 ms per frame, a click in the
  channel picker from about 13.4 ms to about 6.6 ms, panning a large file
  stored on disk from about 12.5 ms to about 5.3 ms, and a single-channel
  file from about 0.77 ms to about 0.61 ms.

- **Files too large for memory now scroll and zoom as fast as small ones.**
  For such a file, Glyde used to have no overview structure (the "pyramid"
  of min/max summaries) to draw from, because it would have cost too much
  memory, so showing the whole file meant reading every sample on every
  frame: about 15 ms per frame for 8 million samples, growing with the file.
  The pyramid is now kept on disk instead of in memory, so it costs no RAM:
  the whole-file view takes about 0.3 ms per frame and no longer grows with
  file size. What is drawn is exactly the same as before. Building it takes
  about 0.1 s per million samples per column after the file is read, and
  disk space of about 9 bytes per sample per column (for a 100-million-row,
  8-column file, about 7 GB), deleted when the file is closed. Glyde checks
  that space first; if it is missing, the file still opens and draws the
  same picture, just as slowly as before when the whole file is on screen.
- **Reopening a file you opened before is now much faster: Glyde no longer
  re-reads its text.** Until now a reopen reused the plot's caches but still
  read and parsed the whole file again. Now, for a file that fits in memory,
  the first open also saves everything the parse found (the values of every
  column, the timestamps, and what was inferred: encoding, delimiter,
  decimal separator, time column, skipped rows), and a reopen of the same,
  unchanged file with the same corrections loads that instead. On a 1 GB,
  9-million-row test file: about 5–6 s for the first open, 0.5 s for a
  reopen. The inference bar is recomputed from the saved results exactly
  as after a parse, so it is always as accurate as on the first open. If the
  file changed, a different correction is applied, or the saved copy is
  damaged or from another Glyde version, the file is simply read again.

  **Assumptions made (please veto):**
  - The saved copy takes about as much disk as the data itself (888 MB for
    that 1 GB file), in Glyde's cache folder, and is not cleaned up
    automatically yet (true of Glyde's other caches too).
  - Files too large for memory are not saved this way (they are read again
    on every open); that waits on a separate decision.
- **Opening a file with many columns for the first time is faster and uses
  much less disk for Glyde's cache.** Glyde keeps a cache of each opened
  file's samples so that reopening it is instant. It used to store the file's
  timestamps once per numeric column, identical every time; now it stores
  them once and every column shares them. On a 1 GB, 8-column test file,
  building the cache went from 2.5 s to 1.7 s, and the cache takes about
  1 GB less disk. Caches written by earlier versions are rebuilt
  automatically the first time a file is reopened.

  **Assumption made (please veto):** the issue asked for your decision
  because this changes the cache's on-disk format. I went ahead with the
  design the issue proposed. The old cache files are simply ignored and
  rebuilt (they are never misread), and old leftover files are not deleted,
  since cache cleanup does not exist yet.
- **Groundwork for the gap view: listing a file's gaps no longer needs
  memory for every gap at once.** Nothing visible changes yet. Glyde can now
  walk through the gaps of any stretch of a file, including a file too big
  for memory, one at a time, instead of only building a full list of them
  for the whole file. A file can have millions of gaps (a new test file
  shows how: when just over half the time steps are short and the rest
  long, every long one counts as a gap), so the upcoming gap view (milestone
  M8) can show them for what is on screen without that cost. How the gap
  view presents them (by page, by pixel column, or a capped list) is still
  to be decided with it.
- **Files open about 2–3× faster, and the plot no longer stutters while the
  mouse is over it.** Measured on a 1 GB, 9.2-million-row,
  8-channel CSV, median of three runs, before → after:
  - A file that fits in memory is fully open and ready to navigate in
    **17 s instead of 45 s** (reading it: 37 s → 12 s; building the zoom
    index: 8.5 s → 4.4 s). The first plot still appears in well under a
    second.
  - A file too large for memory (streamed to disk) shows its first plot in
    **4.4 s instead of 8.0 s** and finishes in **8.9 s instead of 16.7 s**,
    with memory use still flat (about 75 MB).
  - With the pointer resting on the plot, each frame used to take **140 ms**
    on an 8-million-sample file — above the 100 ms budget, so panning and
    zooming visibly stuttered — because the cursor readout re-scanned the
    whole file every frame. It now takes **under 0.1 ms**. Drawing several
    channels is also faster: each frame decimates all channels at once
    instead of one after another (8 channels: worst frames 24 ms → 6.5 ms).
  - Small hitches while a big file was still loading are gone: the work the
    window used to do each time a new partial plot arrived now happens in
    the background.

  Nothing about what you see changes: every value, timestamp, inferred
  format and data type is exactly what it was before, and new tests check
  that bit for bit. The speed comes from no longer doing the same work
  twice (each number used to be parsed two or three times, and the
  partial plots during loading were rebuilt from scratch each time) and
  from using every CPU core while opening.

  **Assumptions made:**
  - **Opening a file now uses all CPU cores for a few seconds**, where it
    used one before. That is the point — it is why it is faster — but on a
    laptop you may hear the fan briefly during a large open.
  - The numbers above were measured on a 4-core Linux machine, not on the
    reference MacBook Air M1; the before/after ratio is the meaningful part.
    `cargo run --release -p glyde-devtools --bin open_perf` reproduces them
    on any machine.
  - Not addressed here, tracked separately: reopening a file still re-reads
    its text in full, and the zoom index of a file streamed to disk
    is still not kept. The cached raw samples still store the
    time column once per channel; sharing it would make the first open
    faster still, but changes the cache's on-disk layout, so it is left for
    its own issue.

- **The memory guard-rail test in CI now also checks the drawing index, not
  just the file open — and the last two places that could have quietly
  reloaded a whole file are gone.** Opening a huge file was already proven not
  to grow Glyde's memory with the file's size. Building the min/max index that
  the plot is actually drawn from was not: it asked for every timestamp and
  every value of a column in one piece, which for a file streamed to disk
  means pulling the whole thing back into memory — the exact problem the
  streaming was there to avoid. Nothing you could do in the app reached that
  code yet, which is why nobody had seen it; it was one wiring change away
  from being reachable, and no test would have caught it. The index is now
  built by reading each column back in small pieces, the guard-rail check in
  CI builds a real index before it measures, and a new test fails the build if
  index-building ever starts growing with file size again. Measured on a 1 GB
  file: the whole open-plus-index cycle peaks at 91 MB, of which 85 MB is the
  index itself and ~7 MB is everything else, flat regardless of file size.
  The index is bit-for-bit the same one as before — same buckets, same peaks
  and troughs, same handling of missing values — this only changes how it is
  read, never what it computes.

  **Assumptions made:** (1) the guard-rail check builds an index for *one* of
  its test file's eight columns by default, not all eight. Reading is now
  bounded, but the finished index still costs about 9 bytes per value per
  column, so indexing all eight columns of a 4 GB file would exceed the memory
  limit on its own merits and would say nothing about the bug this check
  exists to catch. That remaining cost is now filed as an issue, with the
  measurements. (2) Files streamed to disk still get no index in the app
  itself — the plot falls back to reading only what is on screen, exactly as
  before. Turning that on is a separate decision that depends on that issue, so this
  change deliberately does not make it.

- **The memory guard-rail test in CI now runs on a file bigger than the memory
  limit it is meant to protect.** Glyde's most important automated check opens
  a large synthetic file headlessly and fails the build if memory use crosses
  the limit the spec sets. That check had been running on a 100 MB file —
  small enough to fit inside the limit several times over, so it could not
  have caught the very problem it exists to catch. It now runs on a 4 GB file
  against a ~1.75 GB limit on the CI machine: a file that cannot be held in
  memory in one piece at all. The check also runs before the other benchmarks
  now and deletes its file immediately afterwards, so the CI machine's disk
  never has to hold every large test file at the same time.
- **The "no benchmark may get more than 15% slower" rule is now written down
  where it actually happens.** It was documented as an automatic check but ran
  nowhere: rented CI machines are too noisy for a 15% threshold to mean
  anything, so it would have either cried wolf constantly or been widened
  until it never fired. It is now part of the pre-release ritual on the
  reference machine, with the exact commands to run, alongside the full-size
  20 GB memory run.
- **Opening a large file spends less CPU on background indexing while it's
  still loading, so the rest of the app stays more responsive.** As a file
  loads, Glyde periodically refreshes the plot's zoomed-out overview so it
  visibly fills in rather than appearing all at once. Until now, each of
  those refreshes rebuilt the overview completely from scratch — for the
  last refresh on a big file, that meant redoing the same aggregation work
  the first eight refreshes had already done, over and over. Glyde now
  extends the previous refresh's own overview with only the newly-read rows
  instead, producing the identical result for less work. This is
  background-indexing overhead only — a fully loaded file's plot and its
  values are unaffected either way.

  **Assumption made:** none — this is a pure performance change with no
  effect on what is shown. The rare case where a whole-number column holds
  values too large for exact plotting precision still logs that once per
  value, same as before (`docs/SPEC.md` §1.4) — just once per value overall
  now, rather than repeated at every refresh while the file is loading.

- **Reopening a file you've already viewed builds its plot's zoomed-out
  overview faster, instead of redoing that work from scratch every time.**
  When Glyde opens a file, it precomputes a multi-resolution "overview" of
  each numeric column so panning and zooming stay smooth (see the panning
  entry below). Until now, that overview was thrown away the moment the
  file was closed, so opening the same file a second time rebuilt it from
  nothing — wasted work for a file that had not changed at all. Glyde now
  saves each column's overview to a small cache file after building it, and
  reuses that cache on a later open of the same file (matched by its path,
  size, and last-modified time — the moment any of those change, the cache
  is skipped and a fresh one is built, so nothing stale is ever served).

  **Assumption made:** this covers the initial overview only, for files
  small enough to load into memory outright. It does not yet change how
  long the very first open of a file takes, and files too large to fit in
  memory (which stream from disk instead, see below) do not benefit from
  this yet either — that remains open as its own follow-up.

- **Reopening a file also speeds up how it looks when you zoom all the way
  in, not just the initial zoomed-out overview.** The entry above sped up
  the min/max overview a reopened file builds; deep-zoomed views — where the
  plot has zoomed in far enough to show individual raw sample points rather
  than the min/max overview — still recomputed their samples from scratch on
  every reopen. Glyde now caches those raw samples the same way, to the same
  on-disk cache keyed by path, size, and modification time.
  For a file with whole-number columns (counts, IDs, raw ADC readings), those
  values have to be converted before they can be plotted, one value at a
  time; a reopen now does **none** of that conversion work, where before it
  did all of it. Nothing changes about what is drawn
  — the cached values are exactly what a fresh read would produce, proven by
  a test that opens the same file twice under deliberately mismatched
  in-memory data and confirms the second open still serves the correct,
  cached values rather than recomputing from whatever happened to be passed
  in, and by a second test that counts the conversion work itself: a first
  open converts each column exactly once, a reopen not at all. (the follow-up the entry above left open)

  **Assumption made:** this covers the same scope the entry above does —
  files small enough to load into memory outright, not the disk-streamed
  path for very large files, for the same reason (walking a
  streamed file's raw samples end to end to build a cache would reintroduce
  the proportional-memory problem the disk-streaming path exists to avoid).
  A still-loading file's growing preview is also unaffected — only a
  *completed* open builds and reads this cache. And this still does not make
  reopening a file skip re-reading it from disk in the first place: the file
  itself is always re-parsed on every open; only the per-column pyramid
  overview and now the raw samples are served from cache instead of
  recomputed. Skipping the re-parse itself is a bigger, separate question,
  not attempted here.

- **Panning and zooming a large file is now smooth, and a one-sample spike
  never disappears.** The time-domain plot used to draw every single raw
  sample on every frame, however many rows the file had — fine for a small
  file, but a file with millions of rows meant redrawing millions of points
  every time you moved the mouse, which is why panning or zooming a big file
  could stutter or freeze. Glyde now draws one min/max bar per pixel column
  instead, recomputed from the exact data every frame as you pan and zoom
  (never a resampled or averaged approximation), so the amount of work stays
  tied to how wide your window is, not how many rows the file has. A
  one-sample spike still always shows up, at any zoom level, because the
  min/max bar always includes it even when many other samples are collapsed
  into the same pixel column; zoom in far enough and the view switches back
  to drawing individual points, one per sample, exactly as before.

  A gap (a run of missing/NaN readings) still shows up as a visible break in
  the plot rather than being smoothed over, same as always (`docs/SPEC.md`
  §1.3).

  Measured on a synthetic 8-million-sample file, one simulated pan/zoom
  frame: **4.75 seconds before → well under a tenth of a millisecond after**
  (a new automated benchmark now fails the build if this ever regresses,
  checked for both a whole-number column and a decimal one — the first
  version of this fix only measured a decimal column and missed that
  whole-number columns still had to be re-converted on every single frame).

  **Assumption made:** for a very large file that had to be streamed from
  disk instead of held in memory (`docs/SPEC.md` §5.1's affordability check),
  the fast, precomputed version of this speedup is not built for the parts of
  the file that arrived after the plot first appeared — Glyde still draws
  those correctly, just by scanning the visible range directly rather than
  from a cache. In practice this only matters on files large enough to spill
  to disk in the first place; a follow-up on making that instant too is
  tracked as its own issue.

  **Assumption made:** a pan or zoom that lands entirely past the edge of
  your data — nothing in view at all — now snaps the view back to show
  everything, rather than showing an empty plot with no obvious way back.
  Deliberate: the same rule is what makes the plot show your data the
  instant a file opens (below), and there was no way to tell the two apart.

  Two real bugs were caught and fixed before this shipped, both from
  actually opening a file and looking at the result rather than only running
  the test suite: opening a plain, ordinary file first showed a **completely
  empty plot** until you clicked "Fit to data" — caused by the new per-frame
  drawing logic asking "what's currently on screen?" before anything had
  ever been put on screen, a chicken-and-egg gap the previous "draw
  everything, always" approach never had. And once "Fit to data" was
  clicked, a small file's points showed up **scattered and disconnected**
  instead of joined by a line, because the new code only knew how to draw
  either a connected line-plus-markers for zoomed-in data *or* isolated bars
  for zoomed-out data, and had confused which one a small, fully-zoomed-in
  file needed. Both are fixed and covered by tests that reproduce the exact
  scenario (a real corpus file rendered on a brand-new plot, with no clicks
  simulated) so they cannot silently come back.

- **Opening a big file now costs the same memory whatever its size — about
  10 MB.** The previous entry got a 2 GB file down from 7.16 GB of memory to
  0.90 GB by keeping the sample data on disk, but the figure was still a
  *fraction* of the file (0.42×), so it kept growing: a 10 GB file would have
  needed ~4.2 GB, right at the ceiling Glyde promises to stay under
  (`docs/SPEC.md` §5: `min(25% of your RAM, 4 GB)`), and over it on a smaller
  machine.

  What was left growing was not your data — that is fully on disk — it was the
  handful of *statistics* Glyde works out about the time column every time it
  opens a file: the typical spacing between samples, where the gaps are, and
  whether the sampling is regular enough for a PSD. Those were computed by laying
  every gap between consecutive samples out in memory at once and sorting them.
  Glyde now reads the time column back a small piece at a time and works the same
  numbers out without ever holding them all, so the cost no longer depends on how
  many rows there are.

  Measured with the memory harness on the generated test fixtures (an ISO 8601
  timestamp column plus eight numeric columns), before and after, on the same
  files:

  | Fixture | Peak memory before | Peak memory after |
  |---|---|---|
  | 2 GB | 895 MB (0.42× the file) | **10.7 MB (0.005×)** |
  | 8 GB | not measured (0.42× predicts ~3.6 GB) | **10.3 MB (0.001×)** |

  A 2 GB file and an 8 GB file now cost the *same* memory to open — 10.7 MB and
  10.3 MB, a difference smaller than the run-to-run noise. That is what "flat"
  means, and it is what `SPEC.md` §5 asks for. The 4 GB ceiling is no longer
  anywhere near in play: a 20 GB file should open in the same ~10 MB.
  Opening is not slower: the same 2 GB file took 37.6 s before and 38.4 s after
  (within run-to-run noise), because the new method usually settles the answer in
  a couple of quick passes where the old one had to sort millions of values.

  **Nothing about the results changed.** The spacing, gap count, regular-vs-
  irregular verdict, and out-of-order/duplicate timestamp counts are the same
  numbers as before, not approximations of them: the new method finds the *exact*
  same middle value a full sort would have found, and every existing test —
  including the torture corpus's file-by-file expected results and the
  hand-checked timestamp tests — passes unchanged. A property test cross-checks
  the new method against a plain sort on 256 random series per run, and another
  checks that reading a series in tiny pieces gives the identical verdict to
  reading it whole.

  **Assumptions made:**
  - **Nothing in `SPEC.md` needed reinterpreting.** §2.2 defines its rules
    against the *median* spacing, and the median is the one statistic that cannot
    be computed in a single bounded pass. Rather than substitute a cheaper
    approximation (a running average, a sampled subset) and quietly change what
    the app reports, Glyde re-reads the time column a few times to get the
    genuine median. Fidelity over speed, per the golden rules.
  - **Where the extra reading happens.** Re-reading comes from the scratch files
    Glyde already wrote, or from memory for a file small enough to fit — never
    from re-parsing your original file, which is still read exactly once.
  - **A file with an implausible number of gaps.** Gap *counting* is now
    unbounded-file-safe, but the gap *list* (which a future gap view will draw)
    is still built in memory. A normal file has a handful of gaps; a
    deliberately pathological one could have millions. Noted as a backlog issue,
    not a change here.
- **Big files no longer eat memory in proportion to their size.** Before this
  change, opening a CSV cost roughly **3.3× the file's size in RAM** — so a
  2 GB file needed about 7 GB, which is past the memory ceiling Glyde promises
  to stay under (`docs/SPEC.md` §5: `min(25% of your RAM, 4 GB)`) and, on a
  smaller machine, past what the machine actually has. That is the freeze/crash
  risk `SPEC.md` calls the most serious class of bug in this product.

  Glyde now works out, **before it reads a single row**, how much memory a file
  would need. If it fits the budget, nothing changes — the file is read exactly
  as fast as before. If it does not, Glyde reads the file in small pieces and
  writes each column straight to a scratch file on disk as it goes, instead of
  building the whole thing in memory first. The plot then reads from those
  scratch files.

  Measured on this branch, opening the generated test fixtures (an ISO 8601
  timestamp column plus eight numeric columns):

  | Fixture | Peak memory before | Peak memory after | Which path |
  |---|---|---|---|
  | 0.5 GB | 1.79 GB (3.34× the file) | 1.79 GB (unchanged) | in memory — it fits the budget |
  | 2 GB | 7.16 GB (3.34×) — **over the 4.21 GB ceiling** | **0.90 GB (0.42×)** | spilled to disk |

  So a 2 GB file went from needing 7 GB to needing 0.9 GB — an 8× reduction,
  and comfortably inside the ceiling instead of 70% past it.

  **What this does not yet do:** peak memory is smaller, but it still grows with
  file size (about 0.42× of it) rather than being completely flat. The remaining
  growth is not the sample data any more — that part is fully on disk now — it
  is the *statistics* Glyde computes about the time column when it opens a file
  (spacing, gaps, regular-vs-irregular sampling), which still look at every row
  at once. Extrapolating, a 10 GB file would need about 4.2 GB, which is right
  at the ceiling on a 16 GB machine and over it on a smaller one. That is
  tracked separately; this change was scoped to the sample data.

  Nothing about the data itself changed: a file opened through the disk path
  gives byte-for-byte the same values, the same column types, and the same
  timestamps (including per-row time-zone offsets and preserved NaN gaps) as
  one opened in memory. A test opens the same file both ways and compares them
  field by field.

  **Assumptions made:**
  - **How the memory estimate is made.** Glyde predicts a file's cost from its
    first 1 MB — average row length, column count — and deliberately errs on the
    high side. Over-estimating sends a file down the (correct but slower) disk
    path unnecessarily; under-estimating risks the freeze this change exists to
    prevent, so the trade is one-sided. `SPEC.md` does not specify a formula.
  - **Scratch files are never cleaned up, and are not reused yet.** They live in
    the OS cache directory keyed by the file's path, size and modification time,
    so reopening the same file overwrites rather than accumulating — but a
    *different* big file adds a new set. Reading them back to make a reopen
    instant is a separate issue; deleting old ones was already a tracked gap.
  - **A big file's plot fills in from a capped preview.** Both paths still draw a
    growing plot while a file loads. For a spilled file the growing plot is built
    from the first 200,000 rows kept in memory; past that it stops growing and
    the complete plot appears when the read finishes. (Drawing directly from the
    scratch files while they are still being written is not safe on all three
    OSes Glyde ships on, so the preview is capped instead — which also keeps its
    memory cost fixed at roughly 20 MB whatever the file's size.)
  - **If your machine has no usable cache directory**, a file too large for the
    budget is refused with a clear message rather than attempted anyway
    (`SPEC.md` §5.1: never start an action that would run the machine out of
    memory).
  - **Non-UTF-8 big files** (Latin-1, Windows-1252, UTF-16) are decoded in small
    pieces too, so they get the same benefit; the character-by-character result
    is identical to before, including how invalid bytes are replaced.

### Documentation
- **Milestone 3 engineering work is finished; hands-on checks remain.** The
  status report below was written when M3's engine existed but was not
  connected to the app; that wiring has since been built, and
  `docs/M3-CLOSEOUT.md` records the changes. Automated checks cover the
  first-plot, memory, spike, sample-convergence and cache-reuse paths. The
  maintainer's five hands-on checks on real files, including end-to-end reopen
  timing, are still pending.

  **Four things M3 deliberately does not do**, all written down rather than
  quietly left out. (1) Reopening a file reuses the plot caches, but Glyde
  still reads and re-interprets the file's text every time, so the inference bar
  is worked out afresh on each open — making that instant too needs a much
  bigger change and is now its own item. (2) A file too large to fit in memory
  still gets no index built for it; it plots correctly by reading only what is
  on screen, just without the index to accelerate it. (3) Nothing automatically
  measures scrolling smoothness for those very large files — it is checked by
  hand. (4) One internal list used by a future gaps view could in principle grow
  with file size; no real file has ever triggered it, and the view that would
  use it does not exist yet. Each of these is tracked as its own issue.

- **New: `docs/M3-CLOSEOUT.md` — an honest status report on Milestone 3, plus a
  plan to finish it.** No app behavior changes in this entry; it is analysis.

  The short version: **M3's engine is built and tested, but it is not connected
  to the app.** The min/max pyramid, the decimation query, the disk cache that
  should make reopening a big file instant, and the memory-budget module all
  exist in `glyde-core` and are covered by tests that pass. None of them are
  called by the actual Glyde window. So if you run the M3 maintainer test today:

  - "First plot within ~2 s while indexing continues" — **works.**
  - "Scroll and zoom for 30 s without stutter" — **will not.** Every frame still
    draws every single sample, and memory is still unbounded.
  - "A one-sample spike stays visible at every zoom level" — happens only by
    accident (because everything is drawn), not because decimation guarantees it.
  - "Zoom in until it converges to individual points" — there is nothing to
    converge *from* yet.
  - "Close and reopen the big file → instant" — **will not.** The cache is never
    written or read by the app; a reopen re-parses the whole file.

  Nothing here is broken or a regression — the integration step was simply never
  scheduled as its own item. Four new issues now track it,
  and `docs/M3-CLOSEOUT.md` lays out the order to do them in.

  **One thing worth your attention right now, separate from M3:** a CSV whose
  timestamps look like `2026-01-01 00:00:00` (space between date and time — one
  of the most common exports there is) **does not open at all** today. It fails
  with an error instead of a plot. That is an M2 gap that was
  missed, and it also blocks the "click to correct a field" work in M4.

  **The one decision waiting on you** is how to bound memory when
  reading a large file. Two of the four new issues depend on which way you go,
  so it is the first domino. `docs/M3-CLOSEOUT.md` §R0 recommends going straight
  for the real fix rather than the stopgap, and says why.

### Added
- The inference bar (the row above the plot showing what Glyde detected about
  a file — encoding, delimiter, decimal separator, time column, timestamp
  format, sample count, sampling class) is now collapsed by default instead
  of always taking up space, and opens itself automatically the moment any
  one of those detections is low-confidence — e.g. a file with a genuinely
  ambiguous date column. A clean, unambiguous file now shows a single
  discreet header line; nothing is hidden that needs your attention
  (`docs/SPEC.md` §1.2, `docs/ROADMAP.md` M4 "Inference bar widget"). One-click
  correction of an individual field is still a separate, later item.

  **Assumptions made:**
  - The collapsed/expanded state is remembered per file (keyed by its path),
    so opening a different low-confidence file always opens expanded even if
    you'd previously collapsed a different file's bar, and re-opening a file
    you'd manually expanded stays expanded. Nothing in `docs/SPEC.md` §1.2
    specifies this precisely; worth a veto if "one collapsed/expanded
    preference for the whole app" was intended instead.

- Internal groundwork, no visible app behavior change: reopening a large file
  no longer has to recompute its min/max zoom index ("pyramid") from the
  cached raw samples every time — the pyramid itself is now also written to
  a small cache file the first time a file is opened, keyed the same way as
  the raw-sample cache (source path + size + modification time), so a
  reopen reads the already-computed index straight back instead of
  redoing that work (`docs/ROADMAP.md` M3 "Pyramid level spill",
  `docs/ARCHITECTURE.md` §The index). This closes the last gap that section
  flagged as deferred. Nothing in `glyde-app` calls this yet — like the
  raw-sample cache before it, this lands the storage layer, proven by tests,
  not the wiring into the running app (that follow-up is a chunked/streaming
  large-file reader, tracked separately, `docs/ARCHITECTURE.md` §The index).

  **Assumptions made:**
  - This cache is a plain file read/written sequentially, not
    memory-mapped like the raw-sample cache: the pyramid query engine's
    locked signature takes an owned pyramid, not a borrowed cache view, so a
    hit here copies the already-computed bucket data back into memory rather
    than mapping it in place. The saving is skipping the recomputation (and
    not needing the raw-sample cache open at all to do it), not a zero-copy
    reopen. Worth a veto if a fully zero-copy pyramid reopen is expected
    instead.
  - Same known gap as the raw-sample cache before it: nothing prunes old
    cache files yet (no size cap, no eviction) — tracked as a pre-existing,
    not new, limitation.

- Opening a large file now shows a growing plot within a couple of seconds
  instead of a bare spinner for the whole open: the background indexer reads
  the file in progressively larger chunks and sends each chunk's data to the
  window as soon as it's ready, so the plot fills in — more rows, further out
  on the time axis — while the rest of the file keeps loading in the
  background. Nothing about the final result changes; this only affects how
  quickly *something* appears on screen for a file too big to open instantly.
  Small files (a few tens of thousands of rows or fewer) open exactly as
  before — they finish before the first progress update would even fire.
  (`docs/ROADMAP.md` M3 "Background progressive build emitting partial
  levels".)

  **Assumptions made:** the background build also computes each chunk's own
  min/max index ("pyramid") over the rows read so far, matching what the
  final, complete file's index would show for that same prefix — this is
  tested in `glyde-core`, but the on-screen plot itself still draws every raw
  point directly (as it has since M2) rather than the aggregated index, since
  no roadmap item yet asks the time view to switch to index-based rendering.
  Progress checkpoints are spaced at a doubling row-count schedule (20,000,
  40,000, 80,000, ...) rather than a fixed interval or a wall-clock timer, so
  that re-deriving each checkpoint's data never costs more in total than
  reading the file once — this keeps the ≤30s/10GB full-build budget intact
  even on a file with many checkpoints.

  This is also the first code path that runs real ingested integer columns
  through the min/max pyramid, which surfaced a pre-existing gap (review
  finding on this PR): a whole-number column value larger than about 9
  quadrillion (2⁵³, `f64`'s exact-integer limit) loses precision when
  converted for the pyramid, the same way it already silently does for the
  on-screen plot line (SPEC §1.4's mandatory flagging for this case,
  `docs/ROADMAP.md` M8, was never implemented for either). This PR adds a
  `warn`-level log line when that happens, so the loss is at least visible
  in the log file even though the inference-bar warning M8 also promises
  still doesn't exist — flagging this now rather than letting a second
  silent call site accumulate on top of the first.

- Resolves the `blocking-decision` issue on the CI "Performance gates"
  job, which previously passed unconditionally: `generate_fixtures` and
  `memory_gate` are real now (a synthetic CSV fixture writer and a headless
  peak-RSS harness), and the `index_build`/`viewport_query` `criterion`
  benches assert against the `docs/SPEC.md` §5 budgets and fail the build on
  breach, instead of being no-op stubs. No visible app behavior changes.

  **Decisions made (per the maintainer's comment):**
  - The 20 GB memory-gate fixture QUALITY §3 describes does not fit a
    GitHub-hosted runner's 14 GB of SSD. CI now generates a smaller
    fixture instead (size set by `ci.yml`'s `$GLYDE_BENCH_FIXTURE_GB`); the
    true 20 GB run moves to the maintainer's manual QA ritual (QUALITY §5).
    The peak-RSS budget itself does not scale with file size, so the
    invariant it protects — a file must never be materialized whole in RAM —
    is still exercised at the smaller size.
  - CI enforces the absolute SPEC §5 ceilings only (build-blocking). The
    QUALITY §3.2 ">15% vs main" regression comparison is not computed in CI
    — shared, virtualized runners are too noisy for that threshold to mean
    anything — and is instead a manual `cargo bench` run on the SPEC §5
    reference machine (MacBook Air M1), where `criterion`'s own local
    baseline comparison already reports a regression with no extra tooling.
  - This PR delivers the code side of both decisions (`glyde-devtools`, the
    two benches). The `ci.yml` fixture-size change and the matching
    `docs/QUALITY.md` §3 wording are hard-denied files for an agent session
    to edit and are included as ready-to-paste diffs in the PR description
    for the maintainer to apply by hand, per `docs/ROUTINES.md`'s CI rule.
  - Two benched paths QUALITY §3 lists are still out of scope: Parquet index
    build (no Parquet `Reader` is registered in `ingest` yet) and cold start
    (an app-level, windowed metric with no headless harness in `glyde-core`).
    The `welch` bench stays a stub — `dsp::welch` itself is `todo!()` until
    `docs/ROADMAP.md` M5.

### Fixed
- Resolves the `blocking-decision` issue left by the torture-corpus
  gate's discovery that one file's answer key ("ragged rows", corpus case
  21) disagreed with the real sampling-classification statistic. Checked the
  arithmetic myself: after this file's two malformed rows are correctly
  skipped, the 3 surviving samples have a genuine 3x swing between
  consecutive intervals (1s, then 3s) — a real irregularity, not a formula
  artifact of the statistic. The sampling-classification code (already
  reviewed, and still correct on every other corpus case) is unchanged; the
  file's answer key is corrected from "uniform" to "irregular", and the
  torture-corpus gate now checks this file like every other one instead of
  skipping it.

### Added
- No visible app behavior change yet: resolves a `blocking-decision` issue on how a file's time axis maps into the min/max decimation pyramid
  from `docs/ROADMAP.md` M3. A file with a real calendar timestamp column
  and a file with a plain progressive numeric index (e.g. a bare row
  counter) are Glyde's two supported time-axis kinds; the pyramid needed one
  consistent way to represent both. Decided: a timestamp column's own
  internal representation is used as-is, and a progressive numeric column is
  converted using a fixed, documented scale factor chosen to preserve its
  precision — so zooming and panning aggregate by true position along the
  axis, not by row count, the same way for either kind of file. This lands
  the conversion, tested directly; it is not yet wired into the plot itself
  (that follow-up work is `docs/ROADMAP.md` M3's remaining pyramid items).

  **Assumptions made:**
  - The progressive-axis scale factor is invented (`docs/SPEC.md` §2.1 does
    not specify one): it is precise to nine fractional digits and exact for
    values well below ~10²⁹ in magnitude. No realistic progressive index
    (a row counter, a sample number, a simple elapsed-time float) is
    expected to exceed either limit; flagged here in case a real file
    proves otherwise.

### Fixed
- A timestamp column using a fractional (decimal) epoch value — e.g.
  `1770000000.5` seconds, or the millisecond/microsecond/nanosecond
  equivalents — is now recognized and read correctly, matching
  `docs/SPEC.md` §2.1's "integer or float" epoch formats. Previously only a
  whole-number epoch column opened; a file with even one fractional epoch
  value in its time column failed to open at all. Every fractional digit is
  preserved exactly (never rounded through a floating-point number), the
  same fidelity guarantee the LabVIEW-epoch and Excel-serial-date formats
  already have.

  **Assumptions made:**
  - A fractional epoch value upconverts to nanosecond precision (or
    picosecond, for a fractional nanosecond value) internally, mirroring
    the precision ceiling every other textual timestamp format in this
    codebase already uses — not a new convention invented for this fix.
  - A field whose fraction is all zeros (e.g. `3850027200.0`) is treated the
    same as a bare integer for the purpose of telling a genuine epoch-seconds
    column apart from a LabVIEW-epoch column written with a trailing `.0` —
    torture-corpus case 34 is exactly this shape, and this is what already
    let it be told apart from epoch-seconds before this fix. A column
    written with a meaningless-but-nonzero fraction on every row (unlikely
    in practice) is now read as float epoch seconds rather than LabVIEW
    epoch; worth a veto if a real file's export tool does something like
    that.
  - No new torture-corpus case was added for this (the existing 56-case
    corpus is a fixed, numbered set); instead, dedicated unit tests exercise
    the fractional epoch parse/format round trip directly, the same way the
    LabVIEW/Excel fractional round trip already is one file above this in
    `crates/glyde-core/src/time/format.rs`.

  **Caught and fixed by maintainer review before merge:** a pre-1970
  (negative Unix epoch) timestamp with a fractional part parsed to the wrong
  instant — `"-100.25"` came out as -99.75s, and `"-0.5"` lost its sign
  entirely and came out *positive*, with nothing flagged (exactly the
  "wrong-but-silent" failure CLAUDE.md Golden Rule 2 forbids). The bug was
  reachable through ordinary automatic inference, not just a manual format
  override: a column of pre-1970 fractional epoch-seconds values would have
  been auto-detected and silently mis-parsed. The formatter had the mirror
  problem for negative values (its `div_euclid`/`rem_euclid` decomposition
  produced non-canonical text, e.g. -100.25s formatting back as "-101.75").
  Both now decompose sign and magnitude separately; new tests cover a
  negative fractional value, the `-0.x` sign-loss case specifically, and
  detection through inference.

### Added
- No visible app behavior change yet (this lands the rendering engine, not
  the plot itself — that follow-up wires it into `glyde-app`): the min/max
  decimation pyramid used to render any file, of any size, as it's zoomed
  and panned is implemented and locked by its golden tests
  (`docs/ROADMAP.md` M3, `docs/SPEC.md` §3.1). A one-sample spike stays
  visible no matter how far you zoom out; zooming in far enough always shows
  the true individual samples.

  This also resolves a `blocking-decision` issue on *where the raw
  samples a large file's viewport queries read from actually live*, since
  CSV data exists only as text and cannot be memory-mapped as typed numbers
  the way a Parquet file can. Decided: a typed cache of each opened file's
  decoded samples is written once, streaming, to a small cache folder on
  your machine (the OS-standard cache location, next to where Glyde already
  planned to keep its index); reopening a file you've opened before reads
  straight from that cache instead of re-reading the original file. This
  cache uses noticeably more disk space than the original file while it
  exists — the maintainer should weigh in if that trade-off
  needs revisiting before large real files are opened through it.

  **Assumptions made:**
  - Only the raw samples are cached on disk so far; the pyramid itself is
    still rebuilt (quickly, from the cache) each time a file is reopened
    rather than also being loaded from disk. Full "reopen is instant for
    everything" is tracked as a follow-up, not silently treated as done.
  - The cache is never cleaned up automatically yet (no size cap, no
    least-recently-used eviction) — it only grows. Flagged as a known gap,
    not a silent limitation.
  - This PR does not yet change how `glyde-app` reads a file end to end for
    files too large to fit in memory (that still needs a streaming CSV
    reader feeding the new cache row by row); it lands the storage layer and
    the rendering engine that decision was blocking, both proven by tests,
    ready for that follow-up to build on.

- Opening a file now shows an inference bar above the plot with everything
  Glyde inferred about it: encoding, delimiter, decimal separator, time
  column, timestamp format, sample count, and sampling classification
  (`docs/SPEC.md` §1.2's mandatory transparency rule, `docs/ROADMAP.md` M4).
  Any field Glyde could not resolve with full confidence — e.g. a genuinely
  ambiguous encoding guess, or a header row that could not be confidently
  located — is now labeled "(low confidence)" right next to it, instead of
  being presented the same as a confident inference.

  **Assumptions made:** `docs/SPEC.md` §1.2 says "confidence is tracked per
  inference" but does not define what makes an inference confident, so this
  PR picks concrete rules per field, each worth a veto if it doesn't match
  intent:
  - Encoding: a byte-order mark, or a sample that decodes cleanly as UTF-8, is
    "High"; only a real statistical guess among competing encodings (e.g. a
    genuine Windows-1252 file) is "Low".
  - Delimiter: "High" only if every sampled line agreed on the column count
    under the winning delimiter.
  - Decimal separator: "High" only if one separator (`.`/`,`) strictly
    outvoted the other in the sample; a tie, including no numeric evidence at
    all, is "Low".
  - Time column name: tied to whether the header row itself was confidently
    located.
  - Timestamp format: "Low" exactly when SPEC §2.1's day/month or
    epoch-seconds/LabVIEW-epoch ambiguity rule had to fall back to a default.
  - Sample count and sampling classification are reported facts, not guesses,
    so they carry no confidence label.

  This is the first of two `docs/ROADMAP.md` M4 items: the bar is currently
  always-expanded and read-only. A later item makes it collapse by default,
  auto-expand only when something is low-confidence, and offer one-click
  correction.

- No visible app behavior change: gap detection and sampling classification
  (used to decide whether a file's time index is `Uniform`,
  `SegmentedUniform`, or `Irregular`, `docs/SPEC.md` §2.2–2.3) now write to
  the log file, matching every other ingestion decision Glyde already logs.
  Previously these two decisions were silent, which meant support couldn't
  see them in a bug report's logs.

  **Assumptions made:**
  - Logged at `info`, not `warn`: `CLAUDE.md` names "detected gaps" among the
    decisions logged at `info`, and a classification is a routine decision
    rather than a recoverable anomaly, so both new log lines use `info!`.

- Internal only, no visible app behavior change yet: Glyde now computes a RAM
  budget from the machine's total memory at the point it's asked for (`min(25%
  of system RAM, 4 GB)`, `docs/SPEC.md` §5's "Peak RSS" cap), and offers a
  reusable "does this fit?" check ahead of any single action. Nothing in the
  app calls it yet — the index build and PSD paths that will actually refuse
  an oversized action and offer an affordable alternative (`docs/SPEC.md`
  §5.1) are later `docs/ROADMAP.md` M3/M5 items. This lands the foundation
  those depend on (`docs/ROADMAP.md` M3 "RAM budget module").

  **Assumptions made:**
  - None beyond what M3's roadmap line already specifies — the `min(25% RAM,
    4 GB)` formula and "check before acting" behavior are taken verbatim from
    `docs/SPEC.md` §5/§5.1, not invented.

### Fixed
- Time-domain view: a series with a gap (a NaN run in the middle) now stays
  one consistent color across the gap instead of switching to a different
  color on the other side, which made a single series with a gap look like
  two different series. Each series is assigned one color, shared
  by every line segment on either side of a gap and by that series' point
  markers.

  **Assumptions made:**
  - The assigned colors reuse `egui_plot`'s own default per-item palette
    formula (equally spaced hues via the golden ratio), but stepped once per
    series rather than once per draw call as `egui_plot` itself does — so
    this does *not* leave a gap-free series looking exactly as before: today,
    a series' line and its point markers already get two different
    auto-assigned colors, even with no gap. Every series' color shifts
    relative to before, and a series' line now finally matches its own point
    markers, which it never did previously.

- Time-domain view: the x-axis tick labels now show a formatted date/time
  (e.g. `2026-01-01T00:00:00Z`) instead of the raw seconds-since-epoch number
  (e.g. `1767225600`) for files with an absolute timestamp column. The
  cursor readout already formatted timestamps correctly; only the axis tick
  labels themselves were showing the raw number. A progressive
  numeric index (no calendar meaning) still shows its plain number, matching
  prior behavior.

  **Assumptions made:**
  - None beyond what the issue already specified: the axis reuses the same
    `format_timestamp`/format the cursor readout already uses, so the two
    stay consistent. Each tick's displayed UTC offset is taken from the
    nearest real sample rather than always the file's first sample, since a
    source column can carry a different offset per row (e.g. a DST
    transition partway through the file) — this was caught in self-review
    before push, not part of the original issue's text.

- Opening a delimited-text file (`.csv`/`.tsv`/`.txt`) uses meaningfully
  less memory than before: measured on a synthetic fixture, peak memory use
  while opening a file dropped from ~12.75x the file's own size to ~7x
  (the still-open third root cause of the memory peak). The
  ingestion path used to capture every field of every row as its own
  small text allocation before deciding each column's type (numbers,
  booleans, text); it now appends each column's raw text into one shared
  buffer per column instead, with typing reading straight from that
  buffer rather than from a copy of it. No visible behavior change — the
  same values, same dtype decisions, same skipped-row handling as before,
  just materially less memory spent getting there. `docs/SPEC.md` §5's
  full memory budget is still not met (that needs `docs/ROADMAP.md` M3's
  chunked/bounded reader); this is a real step toward it, and the peak-RSS
  regression test's threshold has been tightened to lock in the
  improvement.

  **Assumptions made:**
  - This closes out the text-capture work in full and, with it, the
    memory-peak investigation (whose remaining scope was exactly that). No product behavior changed, so
    nothing here is a decision the maintainer needs to veto — flagged only
    because CLAUDE.md asks every assumption to be named: the exact
    "how much better" number (~7x vs. the ~12.75x baseline) is a
    measurement of one synthetic fixture shape (400,000 rows, three
    numeric columns), not a guarantee for every file shape.

- Opening a file uses noticeably less memory and CPU time than before,
  especially for a clean UTF-8 file (the common case): the ingestion path
  no longer needlessly duplicates the whole file into memory during
  decoding, and opening a file no longer re-reads and re-parses it twice in
  a row. Peak memory use while opening a file is still well
  above what `docs/SPEC.md` §5's budget ultimately requires — the biggest
  remaining cost, capturing every field as its own text allocation before
  it is typed, is tracked in a follow-up issue for `docs/ROADMAP.md` M3 to
  finish. A new (Linux-only, for now) test asserts peak memory use while
  opening a file stays within a generous bound of the file's own size, so a
  regression back toward "many full copies of the file" is caught in CI
  ahead of M3's proper memory-budget gate.

  **Assumptions made:**
  - The investigation named five sub-tasks; this change completes two of them
    (bounding the decode copy, and collapsing the app's two full parses
    into one) plus a coarse version of a third (a peak-RSS test, item 5).
    The remaining, larger structural change — replacing the per-field
    `Vec<String>` capture and the separate typed-`Series` build with
    bounded/streaming accumulation — is filed as its own
    `blocking-autonomous` follow-up rather than folded into this PR,
    per CLAUDE.md's "scope is sacred" and "one item per PR": it is a
    bigger, riskier change that deserves its own review and its own golden
    tests, not a drive-by addition here.

### Changed
- Roadmap bookkeeping only, no app behavior change: ticked the "Time-domain
  view v1" box in `docs/ROADMAP.md`'s M2 milestone. It was left unticked
  when the feature landed because this is a headless container with no
  display server, so the manual click-through the milestone's own
  "proven by: manual" note requires couldn't be run in that session. It has
  since been run by hand (pan, wheel-zoom, box-zoom via right-click-drag,
  fit-to-data, cursor readout, the European-locale file, the
  metadata-preamble file, and a NaN-run file all behave as specified) —
  see the manual test report. M2 is now fully ticked. Two
  small, non-blocking follow-ups were filed from that pass rather than
  fixed inline: NaN-split line segments render in inconsistent colors per
  series, and the x-axis ticks show raw epoch numbers instead of a
  formatted date/time, unlike the cursor readout which already formats
  correctly.

### Added
- Opening a file now shows an actual plot, not just a text summary. Every
  numeric column renders as a line with visible sample markers on a shared
  time axis, and you can pan by dragging, zoom with the scroll wheel or a
  box-select, and click "Fit to data" to snap back to the full range.
  Hovering the plot shows a readout of the exact timestamp and every
  series' exact raw value at the nearest sample — never a rounded or
  decimated approximation (`docs/SPEC.md` §4.1, `docs/ROADMAP.md` M2
  "Time-domain view v1"). This is the small-file, pre-pyramid version of the
  view: every sample in the file is loaded and drawn directly, with no
  decimation yet — that (and the performance work needed for large files)
  is `docs/ROADMAP.md` M3.
  European-locale files (semicolon-delimited, comma-decimal, e.g. `1,5`)
  now plot correctly instead of the value column silently falling back to
  text: decimal-separator normalization, previously inferred but not
  actually applied to column values, is now wired into the file-loading
  path. A run of `NaN`/missing samples (`docs/SPEC.md` §1.3) now always
  shows as a visible gap in the line — the line is split at every `NaN`
  sample rather than relying on the plotting library to do that on its own,
  which review found it does not.

  **Assumptions made:**
  - As with the M2 "single egui window" item, this is a headless container
    with no display server, so the plot could not be clicked through by
    hand in this session. Unlike that item, the actual rendering code path
    (not just the data plumbing behind it) could still be exercised
    automatically: a new test drives the real plotting widget through a
    headless `egui::Context` (no GPU/display needed for that, only for
    `eframe`'s windowing shell) and checks it produces real draw output
    without panicking, snapshotted with `insta`. The roadmap item's
    checkbox is left unticked, matching the prior item's precedent, until
    someone runs the manual click-through this milestone's "proven by:
    manual" note also asks for.
  - A file whose time-index column matches no known timestamp format and
    also isn't a plain number (so it can neither be read as an absolute
    timestamp nor as SPEC §2.1's progressive numeric index) now fails to
    open with a clear message instead of silently opening with an empty
    plot. No corpus case exercises this today; it was previously
    unreachable because nothing actually parsed a progressive index's
    values.
- Glyde now has an actual window. Launching the app opens a single window
  (`docs/SPEC.md` §6) with a "File → Open…" menu and support for dragging a
  file straight onto the window. Either way, opening runs entirely on a
  background thread — the window keeps redrawing and never freezes while a
  file is being read, even before there's a plot to show for it
  (`docs/ARCHITECTURE.md` §Threading model). Once a file finishes opening,
  the window shows its path, row count, any skipped-row count, and its
  detected sampling class as plain text. Opening a file the engine doesn't
  recognize (e.g. a `.parquet` file — not supported until `docs/ROADMAP.md`
  M7) or a file that fails to open shows a clear message instead of doing
  nothing or crashing. Opening a second file while an earlier one is still
  being read (e.g. a quick drag-drop right after another) correctly shows
  the second file once it's ready — the first file's result can no longer
  arrive late and silently replace what's on screen, even though both were
  reading in the background at once. There is no time plot yet — rendering
  the data itself is the next `docs/ROADMAP.md` M2 item; this is only the
  window, the File→Open/drag-drop entry points, and the background-thread
  plumbing connecting them to the engine.

  **Assumptions made:**
  - This is a headless container with no display server, so the window
    itself could not be visually verified by launching it in this session —
    only the background-thread plumbing (`crates/glyde-app/src/plumbing`)
    was exercised by automated tests against real torture-corpus files. The
    roadmap item's checkbox is deliberately left unticked until someone runs
    the manual click-through (File→Open, drag-drop, and opening a file the
    engine doesn't recognize) on a real desktop per this milestone's own
    "proven by: manual" note, so a green roadmap line never implies more
    than CI actually proved.
  - The native "Open…" file dialog (`rfd`) has no headless test backend, so
    it is exercised only by code review and the manual check above, not by
    an automated test.

### Added
- Internal groundwork: the engine can now actually open a delimited-text file
  end to end and report what it inferred — encoding, delimiter, decimal
  separator, which column is the time index, its timestamp format, row
  counts, sampling classification, gap count, and non-monotonic/duplicate
  timestamp counts — instead of each of those living only in its own
  disconnected function as before. This is the "activate the torture-corpus
  gate" milestone item (`docs/ROADMAP.md` M2): every real-world-shaped test
  file in the corpus is now opened for real and checked against its answer
  key on every test run, not just checked for having a well-formed answer
  key. 51 of the 52 non-Parquet corpus files (Parquet itself is a later
  milestone, `docs/ROADMAP.md` M7, and isn't opened by anything yet) now open
  and match their expected result exactly. A file with only one column (just
  a time index, no data to plot) is now also rejected with a clear message
  instead of silently "succeeding" with nothing to show, per
  `docs/QUALITY.md` §1.18. There is nothing to see in the app yet — no
  window calls into this yet (that's the next `docs/ROADMAP.md` M2 item) —
  but this is the first time all of this milestone's ingestion work has been
  proven to work together on a real file rather than only in isolation.

  **Assumptions made:**
  - The time index is always assumed to be the first column. Every one of
    the 56 torture-corpus files puts it there, and none exercises a file
    where it sits elsewhere, so searching among several candidate columns
    isn't implemented; worth a veto if a real file ever puts its time column
    somewhere else.
  - One corpus file (case 21, "ragged rows") turned up a genuine
    disagreement between two pieces of already-existing, already-tested code
    that had simply never been run against each other before now: the
    sampling-classification statistic from an earlier PR calls this file's
    surviving 3 rows "irregular", while its answer key (written even earlier)
    says "uniform". Root cause and options are written up for a
    decision — I did not change either the algorithm or the answer key to
    make them agree, and the new gate explicitly skips this one file with a
    comment pointing at the issue until that's decided.

### Added
- Internal groundwork: for a timestamp column, the engine now detects rows
  that are out of order (a timestamp earlier than the one before it) and
  rows that repeat the exact same timestamp as the one before them
  (`docs/SPEC.md` §2.1). Both are only counted and reported, never acted on:
  an out-of-order row is **not** silently sorted, and a repeated timestamp is
  **not** silently dropped or merged — the eventual inference bar
  (`docs/ROADMAP.md` M4) is what will offer a one-click "Sort" / "Keep as-is"
  choice once it exists. Proven against the two relevant torture-corpus cases
  (one hand-inserted out-of-order row, one hand-inserted exact repeat) plus a
  hand-computed golden test. There is nothing to see in the app yet — this
  plugs into the CSV reader once the rest of `docs/ROADMAP.md` M2 lands.

  **Assumptions made:**
  - `docs/SPEC.md` §2.1 doesn't define "duplicate timestamp" precisely. This
    counts an *immediately consecutive* exact repeat (`timestamps[i] ==
    timestamps[i-1]`), matching how the corpus case for it is shaped and how
    the existing sampling-classification code already reasons about
    duplicate Δt. A value that reappears later in the series without being
    adjacent to its earlier occurrence is not counted as a duplicate today;
    worth a veto if the intended meaning is "appears more than once
    anywhere," not just "repeats its immediate predecessor."
  - The corpus `.expected.json` schema gained two new fields
    (`non_monotonic_count`, `duplicate_timestamp_count`), defaulted to 0 so
    the 54 existing corpus cases unrelated to this check did not need to be
    individually edited — only the two cases this item is proven against
    (36, 37) set them explicitly.
- Internal groundwork: for a timestamp column, the engine now classifies the
  sampling pattern per `docs/SPEC.md` §2.2 — `Uniform` (evenly spaced, full
  signal processing available later), `SegmentedUniform` (evenly spaced in
  bursts separated by gaps, e.g. a logger that pauses between measurement
  windows), or `Irregular` (neither, e.g. an event log). This also lands gap
  detection itself (`docs/SPEC.md` §2.2–2.3: a gap is a spacing more than 10×
  the typical spacing), which the eventual gap view and PSD (`docs/ROADMAP.md`
  M5/M8) will build on. Proven against the three relevant torture-corpus
  cases (a uniform series with realistic millisecond jitter, an irregular
  event log, and a three-burst segmented series) plus a hand-computed
  golden test. There is nothing to see in the app yet — this plugs into the
  CSV reader once the rest of `docs/ROADMAP.md` M2 lands.

  **Assumptions made:**
  - `docs/SPEC.md` §2.2 defines "uniform" as "jitter (robust CV of Δt) ≤ 1% of
    median Δt" but does not name the robust-CV formula. This uses median
    absolute deviation divided by the median (a standard robust dispersion
    measure, and the same "robust MAD-based rule" language `docs/SPEC.md`
    §1.3 already uses for outlier detection) — worth a veto if a different
    formula was intended.
  - A single-sample segment (the tail end of a series right after a gap) and
    a series with fewer than two samples have no spacing to judge jitter
    against, so both are treated as vacuously uniform rather than flagged.

- Internal groundwork: the engine can now also read two more absolute-timestamp
  formats named in `docs/SPEC.md` §2.1 — Excel serial dates (days since
  1899-12-30, e.g. `46023`) and the LabVIEW/NI epoch (seconds since
  1904-01-01, e.g. `3850027200.0`) — and correctly tells both apart from a
  plain epoch-seconds column and from each other by their typical magnitude,
  the same way the four Unix epoch resolutions are already told apart.
  Separately, a timestamp column with more than nanosecond precision (a
  picosecond-resolution log, `docs/SPEC.md` §2.1's "sub-nanosecond sources")
  is now read with every picosecond digit intact instead of being silently
  rounded down to the nearest nanosecond, which is what would otherwise
  happen with off-the-shelf date parsing. Proven against the four relevant
  torture-corpus cases: Excel serial dates, LabVIEW epoch, a
  picosecond-resolution index, and a plain multi-year series (a scale check
  that nothing above breaks ordinary multi-year files). There is nothing to
  see in the app yet — this plugs into the CSV reader once the rest of
  `docs/ROADMAP.md` M2 lands.

  **Assumptions made:**
  - Excel serial dates and LabVIEW epoch values can carry a fractional part
    (a time of day for Excel, sub-second precision for LabVIEW) per
    `docs/SPEC.md` §2.1, but no torture-corpus fixture uses one — every
    value in cases 33/34 is a whole number. Fractional support is
    implemented and covered by two hand-written tests (not a corpus case),
    computed with exact whole-number arithmetic rather than `f64`, so a
    fractional value is never silently mis-scaled; worth a veto if a real
    file's fractional values expose a rounding case these two tests don't.
  - Telling Excel serial dates and the LabVIEW epoch apart from the four
    Unix epoch resolutions (and from a plain progressive-index column) uses
    the same "plausible modern-era magnitude" heuristic already in place for
    the four epoch formats, shifted into each format's own epoch and unit.

    **Caught and fixed by maintainer review before merge:** a whole-number
    LabVIEW-epoch column (no trailing `.0` — an entirely ordinary shape for a
    real LabVIEW/NI export) fell inside the same plausible-magnitude window
    as plain epoch seconds, and epoch seconds was checked first — so such a
    column would have been read as a Unix timestamp roughly 66 years off,
    confidently and with nothing flagged. It's now read the same way the
    `DD/MM` vs `MM/DD` date ambiguity already is: still reported as epoch
    seconds (by far the more common real-world format at that magnitude),
    but marked low-confidence rather than asserted outright, so the
    upcoming inference bar (`docs/ROADMAP.md` M4) can surface it as a
    one-click-correctable guess.
    This isn't written down in `docs/SPEC.md`; flag if a real file's values
    could plausibly fall outside that window.

- Internal groundwork: when a timestamp column uses ambiguous slash-separated
  dates (`25/01/2026` or `01/25/2026`), the engine now works out on its own
  whether the file means day-first (`DD/MM`) or month-first (`MM/DD`), the
  same way a person would: it looks for any date in the column where one of
  the two number fields is bigger than 12 — since no month can be 13 or
  higher, that settles which field is the day and which is the month
  (`docs/SPEC.md` §2.1). If every date in the file is ambiguous even after
  checking (e.g. every row is in the first twelve days of the month), it
  never silently guesses: it defaults to day-first and marks the inference
  as low-confidence, so the upcoming "inference bar" (`docs/ROADMAP.md` M4)
  can show it as a one-click-correctable guess rather than a hidden
  assumption. Proven against the three relevant torture-corpus cases: an
  unambiguous day-first file, an unambiguous month-first file, and a fully
  ambiguous one. There is nothing to see in the app yet — this plugs into
  the CSV reader once the rest of `docs/ROADMAP.md` M2 lands.

### Added
- Internal groundwork: the engine can now read and re-write absolute
  timestamps in the most common formats (`docs/SPEC.md` §2.1) — ISO 8601
  with a timezone offset (`2026-07-22T14:30:00+02:00`) or without one
  (honored as naive local time), and Unix epoch counters in seconds,
  milliseconds, microseconds, or nanoseconds. It also correctly tells a real
  timestamp column apart from a plain row counter: a small column like
  `0, 1, 2, 3, 4, 5` is recognized as having no absolute-time meaning
  (`docs/SPEC.md`'s "progressive numeric" index) rather than being
  misread as a nonsensical timestamp a few seconds after 1970-01-01.
  Proven against the six relevant torture-corpus cases: ISO 8601 with and
  without a timezone, all four epoch resolutions, and the progressive
  row-counter file. There is nothing to see in the app yet — this plugs
  into the CSV reader once the remaining `docs/ROADMAP.md` M2 time-index
  items (Excel/LabVIEW formats and sampling classification) land alongside
  it.

  **Assumptions made:**
  - `docs/SPEC.md` §2.1 says epoch values may be "integer or float"; only
    integer epoch text is implemented here. A float epoch string like
    `"1770000000.5"` has more than one valid spelling for the same instant
    (`"1770000000.500"` means the same thing), which doesn't fit cleanly
    into an exact-round-trip guarantee, and no torture-corpus case exercises
    it yet. Tracked as a follow-up (`backlog` issue) rather than guessed at
    here.
  - Telling epoch seconds/milliseconds/microseconds/nanoseconds apart — and
    telling all four apart from a plain index column — uses a magnitude
    (digit-count) heuristic: a value only counts as a plausible epoch
    timestamp if it falls within roughly the year 2001–2286 range at that
    resolution. This isn't written down anywhere in `docs/SPEC.md`; it's the
    smallest rule that both resolves the four epoch formats correctly and
    keeps a small index-like column (torture-corpus case 35) from being
    misread as an absolute timestamp. Worth a veto if a real file's epoch
    values could plausibly fall outside that window.
  - An ISO 8601 timestamp's timezone offset (e.g. `+02:00`) is now kept
    alongside the parsed instant purely so it can be redisplayed exactly as
    written (`docs/SPEC.md` §2.1: "honor it and display it") — comparisons
    and future signal-processing always use the correctly offset-adjusted
    absolute instant, never the raw offset, so this cannot affect anything
    but on-screen formatting.

### Added
- Internal groundwork: when the dtype engine reads a column of only `0`s and
  `1`s as a boolean flag rather than a whole-number column, it now flags that
  specific call as low-confidence, matching how every other automatic guess
  (encoding, delimiter, header, decimal separator) already carries a
  confidence signal (`docs/SPEC.md` §1.2). Nothing else about dtype
  inference changes — explicit `true`/`false` spellings are still read as
  confidently boolean, and whole numbers, decimals, and free text are
  unaffected. There is nothing to see in the app yet: this is a data-shape
  change to an internal function that isn't wired into the CSV reader until
  the rest of `docs/ROADMAP.md` M2 lands, so no existing behavior can
  regress from it.

- Internal groundwork: the engine can now work out each column's data type
  from the plain text a delimited file actually contains (`docs/SPEC.md`
  §1.4) — whole numbers, decimals, `true`/`false` (spelled as `true`/`false`,
  `0`/`1`, or `TRUE`/`FALSE`), or free text — one column at a time. A run of
  missing (`NaN`) readings is kept as real values and flagged as a single
  gap rather than three separate ones; `Infinity`/`-Infinity` are accepted as
  ordinary numbers, not treated as broken data; and a column with even one
  stray non-numeric entry (a sensor's `"ERR"`/`"OK"` reading mixed in with
  its normal numbers) is kept as plain text in its entirety — the numbers in
  it are never silently parsed out while the odd entries are quietly
  dropped. Proven against the five relevant torture-corpus cases: a run of
  missing values, infinities, a mixed numeric/text column, a boolean column
  spelled three different ways, and a plain text "machine state" column.
  There is nothing to see in the app yet — this plugs into the CSV reader
  once the rest of `docs/ROADMAP.md` M2 lands.

  **Assumption made:** whole-number columns always come out as the widest
  signed integer type (`i64`) and decimal columns always as the widest
  floating-point type (`f64`), never a narrower width. A delimited text file
  has no dtype of its own to preserve the way a typed Parquet column will
  (`docs/ROADMAP.md` M7) — there's only a dtype to infer — so defaulting to
  the widest lossless type is the safe choice until a narrower one is
  actually needed. Also: a column containing only `0`s and `1`s reads as
  boolean rather than as whole numbers, matching torture-corpus case 47's
  `flag_numeric` column; flag if a genuinely numeric 0/1 column should be
  told apart from a boolean one before more of M2 depends on this rule.

- Internal groundwork: the engine can now actually read a delimited text
  file end to end in one streaming pass over the file's bytes, not just
  sniff its shape (`docs/SPEC.md` §1.3, `docs/ARCHITECTURE.md` §CSV). Rows
  whose field count doesn't match the header — a line missing a trailing
  value, an extra stray field — are salvaged out one by one, counted, and
  logged, rather than aborting the whole file; a file that's still being
  written (a truncated last line) opens with everything up to that point
  and the incomplete line quietly dropped; a genuinely empty file is
  reported with a clear "no data to read" message instead of a crash or a
  bogus empty plot. Proven against the 4 relevant torture-corpus cases:
  trailing blank lines and trailing delimiters, ragged rows, a truncated
  final line, and an empty file. There is nothing to see in the app yet —
  this plugs into the full ingestion pipeline once the rest of
  `docs/ROADMAP.md` M2 lands.

  **Assumption made** (flagged by maintainer review before merge, fixed in
  this PR): a file's inferred header/delimiter sample was being cut at a
  raw byte offset, which could panic on perfectly ordinary UTF-8 (a `°C`/
  `µm/s²`-style unit character straddling the cutoff) — now cut at the
  nearest valid character boundary, with a regression test proving it.
  Separately, this reader only tallies row counts; it deliberately does
  not accumulate parsed row data yet, because `docs/SPEC.md` §5.1 ("the
  full file is never loaded") isn't enforceable until `docs/ROADMAP.md`
  M3's RAM-budget module and bounded/chunked reading land — an early
  `Vec` of every row would have baked an unbounded shape into the first
  public consumer of this reader. The file's decoded text itself is still
  held in memory for this milestone's small/clean-file scope; genuine
  bounded reading of multi-GB files is M3's job, not this item's.

- Internal groundwork: the engine can now work out a text file's column
  delimiter (comma, semicolon, tab, pipe, or aligned whitespace), where its
  header row is, and whether its decimals use a `.` or a `,` (`docs/SPEC.md`
  §1.2.2-1.2.4). The three are resolved together, not one at a time: a file
  like `timestamp;value;pressure` / `...;1,5;101,3` is correctly read as
  three semicolon-separated columns with comma decimals, never mis-split
  into extra columns by treating every comma as a separator. A metadata
  preamble of junk lines above the real header is skipped without being
  mistaken for data, and a file with no header at all still gets usable
  column names. Proven against the 9 relevant torture-corpus cases: clean
  comma, the semicolon/comma-decimal trap, tab, space-aligned, pipe, a
  quoted field containing the delimiter, a quoted field containing an
  embedded newline, a 5-line metadata preamble, and a headerless file.
  There is nothing to see in the app yet — like the encoding inference
  before it, this plugs into the CSV reader once the rest of
  `docs/ROADMAP.md` M2 lands.

  **Assumption made** (SPEC.md doesn't fully specify tie-breaking): when two
  delimiter candidates are equally consistent (e.g. a tab-delimited file
  reads just as consistently as generic whitespace), the more specific
  delimiter wins over the generic whitespace fallback. Flagging this so it
  can be vetoed by testing a real file where this matters.

  Following review: header detection now correctly picks the row closest to
  the data when more than one leading line could pass as a header (e.g. a
  units row directly under a label row), per SPEC §1.2.3's wording; and the
  delimiter, decimal-separator, and header results now carry their
  confidence signal (consistency ratio, vote counts, an "ambiguous" flag)
  instead of discarding it, so the inference bar can use it once it's wired
  up (`docs/SPEC.md` §1.2's confidence requirement).

- Internal groundwork: the engine can now work out what character encoding a
  text file uses (`docs/SPEC.md` §1.2.1) — a byte-order mark if the file has
  one, and otherwise a statistical guess between plain UTF-8 and
  Windows-1252 (which also covers Latin-1, since the standard the encoding
  library follows treats the two as identical). A stray corrupted byte in an
  otherwise-clean UTF-8 file is replaced with the standard "unknown
  character" mark instead of misdetecting the whole file's encoding, and
  every replacement is logged rather than silently dropped, per
  `CLAUDE.md`'s "never guess silently" rule. Proven against the five
  encoding torture-corpus cases: a Latin-1-flavored header with `°C`/`µm/s²`,
  Windows-1252 smart quotes, a UTF-8 file with a leading byte-order mark, a
  full UTF-16LE file, and a file with one corrupted byte spliced into an
  otherwise-valid field. There is nothing to see in the app yet — this
  plugs into the CSV reader once the rest of `docs/ROADMAP.md` M2 lands.

### Fixed
- A hole in the project's own automated performance checks (nothing visible in
  the app). The CI "Performance gates" job was reporting success on every run
  while actually running no benchmark at all: the command that runs them was
  failing on a wrong option, but that failure was hidden by the way the command
  was piped into a log file, so the job stayed green regardless. This meant the
  performance and memory budgets `docs/SPEC.md` §5 promises were not being
  enforced even though the CI dashboard showed them as passing — the exact
  "green but never actually checked" failure mode the maintainer relies on CI
  never to hide. The job now runs the benchmarks honestly, and every CI step now
  fails loudly instead of swallowing an error hidden inside a pipe, so once the
  real benchmarks land (`docs/ROADMAP.md` M3) a measurement that exceeds a
  budget will fail the build as intended.

### Added
- Four more golden tests locking in the future time axis (docs/QUALITY.md §2
  Time): every timestamp format Glyde must recognize (ISO 8601 with and
  without a timezone, `DD/MM`/`MM/DD`, epoch seconds through nanoseconds,
  LabVIEW epoch, Excel serial dates) will have to parse and then format back
  to the identical string; a multi-year timestamp span keeps its exact
  nanosecond and picosecond digits instead of the subtle rounding an `f64`
  seconds representation would introduce; and gap detection between samples
  is checked against a hand-computed synthetic series. One of the four
  already runs and passes today — it only proves the timestamp type itself
  can hold picosecond precision exactly — the other three wait on the actual
  time-parsing engine (`docs/ROADMAP.md` M2/M8). Also added the scaffolding
  for two new randomized ("property") tests that will run thousands of
  random inputs instead of fixed examples once their engines exist: one
  proving the zoom/pan rendering can never show a value outside a series'
  own min/max range, the other proving the CSV reader never crashes no
  matter what bytes are thrown at it. Nothing visible in the app yet — both
  are scaffolding for milestones still to come.

### Added
- Internal groundwork: the engine's data model for a single ingested column
  (`Series`). It records a column's values in their original data type —
  boolean, every integer width, `f32`/`f64`, or text — without ever
  converting one type into another, plus a container for anomalies flagged
  against it (missing-value runs, outliers, skipped rows) that nothing yet
  populates. Two rules from `docs/SPEC.md` §1.4 are enforced here already: a
  constant or single-sample column is a valid, ordinary input (not a special
  case to reject), and boolean/text columns know they must never be drawn as
  a numeric line plot — they report that they belong on the future state
  timeline instead. Proven against two torture-corpus shapes: the constant
  series (case 51) and the boolean column shown three different ways in the
  source text (case 47, `true`/`false`, `0`/`1`, `TRUE`/`FALSE`) each parse
  into the same `Bool` model and route to the state timeline, regardless of
  source spelling. There is nothing to see in the app yet — no reader
  populates a `Series` until the rest of `docs/ROADMAP.md` M2 lands; this is
  only the shape the CSV/Parquet readers will build.

### Added
- The eight golden tests for the future PSD (Welch) view, covering every
  guarantee `docs/QUALITY.md` §2 Welch requires: a known sinusoid's peak
  landing at its exact frequency bin with the right recovered amplitude,
  total power summing back to a white-noise signal's known variance (the
  test that catches window-normalization bugs), DC and Nyquist bins never
  being doubled while every other bin is, three different windows
  (rectangular/Hann/Hamming) reporting the same total power for the same
  signal, a large DC offset's spectral leakage disappearing once detrending
  is applied, two simultaneous tones resolving at their correct frequencies
  and relative levels, a 3-segment signal's PSD matching the length-weighted
  average of its per-segment spectra with no window ever crossing a gap
  (proven by injecting a discontinuity at each gap that a leaking window
  would show up as broadband noise), and a "zoomed in" vs. "zoomed out"
  selection of the same raw samples producing bit-identical results. There
  is nothing to see in the app yet — the Welch engine these tests grade is
  `docs/ROADMAP.md` M5, still to come — but the eight tests are committed
  now (skipped for the moment) so that milestone can't ship without
  satisfying every one of them.
- The five golden tests for the future zoom/pan rendering path (decimation),
  covering the guarantees `docs/QUALITY.md` §2 requires: a single-sample
  spike never disappearing however far you zoom out, the rendered min/max
  envelope matching a brute-force scan exactly, each zoom level being an
  exact aggregation of the level below it, zooming in far enough always
  reaching the true individual samples, and a 1 kHz sine wave rendering as a
  clean constant-amplitude band instead of a beat/aliasing pattern. There is
  nothing to see in the app yet — the pyramid/decimation engine these tests
  grade is `docs/ROADMAP.md` M3, still to come — but the five tests are
  committed now (skipped for the moment) so that milestone can't ship
  without satisfying every one of them.
- The final four real-world-shaped test files for the torture corpus
  (`testdata/corpus/`), covering Parquet: a clean Parquet file with a native
  timestamp column, a Parquet file whose value column has nulls, a
  Hive-style partitioned Parquet directory (two date partitions with a gap
  between them), and a Parquet file with a dictionary-encoded (categorical)
  string column, mirroring the string-state case in the CSV set. Each ships
  with a `.expected.json` answer key, same as every other corpus case. This
  is the last of the 56 planned corpus cases (`docs/QUALITY.md` §1) — the
  `corpus_has_all_56_cases` milestone-complete test, committed already but
  skipped until now, is un-ignored in this PR and passes. There is nothing
  to see in the app yet — the Parquet reader that will be graded against
  these still doesn't exist (that's `docs/ROADMAP.md` M7). See "Assumptions
  made" below for the inferred values the maintainer should veto by testing.

### Added
- Ten more real-world-shaped test files for the torture corpus
  (`testdata/corpus/`), covering value-level edge cases: a run of consecutive
  missing (`NaN`) samples, `Infinity`/`-Infinity` values, a single extreme
  outlier (1e12) next to unit-scale values, a numeric column with a few
  stray non-numeric tokens mixed in, a boolean column shown three common
  ways (`true`/`false`, `0`/`1`, `TRUE`/`FALSE`), a string "machine state"
  column, a mostly-empty marker column with a couple of sparse events, whole
  integer values beyond the point where `f64` can represent them exactly,
  a constant (unchanging) series, and a series that is entirely missing
  values. Each ships with a `.expected.json` answer key, same as the
  corpus cases before it. There is nothing to see in the app yet — the
  dtype/value inference that will be graded against these still doesn't
  exist (that's `docs/ROADMAP.md` M2). See "Assumptions made" below for the
  inferred values the maintainer should veto by testing.

### Added
- Nineteen more real-world-shaped test files for the torture corpus
  (`testdata/corpus/`), covering how a file's time index is recognized: ISO 8601
  timestamps with and without a timezone, day-first (`DD/MM/YYYY`) and
  month-first (`MM/DD/YYYY`) dates, a fully ambiguous date that could be read
  either way, Unix epoch counters in seconds/milliseconds/microseconds/
  nanoseconds, Excel serial dates, a LabVIEW-style epoch, a plain progressive
  row counter with no real time column, non-monotonic and duplicated
  timestamps, timestamps with small millisecond jitter, an irregular event log,
  a run made of three separated bursts, a picosecond-resolution index, and a
  multi-year series sampled once a year. Each ships with a `.expected.json`
  answer key recording the expected time column, timestamp format, and sampling
  classification (uniform / segmented / irregular / progressive index). There is
  nothing to see in the app yet — the time-index inference that will be graded
  against these still doesn't exist (that's `docs/ROADMAP.md` M2). See
  "Assumptions made" below for the inferred values the maintainer should veto by
  testing.

### Added
- Internal groundwork: the engine can now tell which built-in reader would
  handle a given file, by looking at its extension (`.csv`, `.tsv`, and
  `.txt` all route to the same delimited-text reader today; anything else is
  reported as an unrecognized format instead of silently failing). This is
  routing only — no file is actually parsed yet, so there is nothing to see
  in the app. It's the first piece of `docs/ROADMAP.md` M2 ("open a clean CSV
  → see a time plot"): the `Reader` trait and format registry that every
  future format (and the real CSV parser) will plug into.

### Added
- Ten more real-world-shaped test files for the torture corpus
  (`testdata/corpus/`), covering structural edge cases: a metadata preamble
  before the real header, a file with no header row at all, duplicate column
  names, a header with a blank column name, a single-column (time-only) file,
  a file with just one data row, trailing blank lines and a trailing
  delimiter on every row, rows with the wrong number of fields, a file
  truncated mid-write, and a completely empty file. Each ships with a
  `.expected.json` answer key. Two of these (the single-column file and the
  empty file) are cases the app must *refuse to open* with a clear message
  rather than crash or silently show nothing — their answer key now records
  that expected failure instead of a successful-open summary (see
  "Assumptions made" below). There is nothing to see in the app yet — the CSV
  reader that will be graded against these still doesn't exist (that's
  `docs/ROADMAP.md` M2).

### Changed
- Roadmap bookkeeping only, no app behavior change: the "CI matrix" box in
  `docs/ROADMAP.md`'s foundation milestone is now ticked. It was left
  unticked previously because `clippy`/`test` didn't yet cover the whole
  workspace (`glyde-app` was excluded) and `fmt`/`clippy` weren't matrixed
  across all three OSes; that gap has since been closed in
  `.github/workflows/ci.yml` (the `lint`/`test`/`gui` jobs together now run
  fmt, clippy `-D warnings`, and tests for every crate on Linux, macOS, and
  Windows) — the checklist just hadn't caught up.

### Added
- Six more real-world-shaped test files for the torture corpus
  (`testdata/corpus/`), covering encoding and character edge cases: a
  Latin-1-safe file with `°C`/`µm/s²` in the header, a Windows-1252 file with
  smart quotes and an em dash in a text column, a UTF-8 file with a leading
  byte-order mark, a full UTF-16LE file, a file with one invalid byte spliced
  into an otherwise-valid UTF-8 field, and a file whose header uses bracketed
  unit suffixes (`Temp [°C]`). Each ships with a `.expected.json` answer key,
  same as the first seven corpus cases. There is nothing to see in the app
  yet — the CSV reader that will be graded against these still doesn't exist
  (that's `docs/ROADMAP.md` M2).

### Changed
- Roadmap bookkeeping only, no app behavior change: ticked the "architecture guard"
  and "`cargo deny check` job" boxes in `docs/ROADMAP.md`'s foundation milestone —
  both have been passing in CI for a while, the checklist just hadn't caught up. The
  "CI matrix" box on the same milestone was deliberately left unticked: unlike the
  other two, it isn't actually satisfied yet (fmt/clippy don't run across all three
  OSes, and clippy/test don't cover the whole workspace) — finishing that item is
  tracked separately.

### Added
- Initial repository scaffolding: product/spec/architecture/quality documentation,
  CI matrix for Linux, macOS and Windows, issue templates.

### Added
- Seven real-world-shaped test files for the "torture corpus" (`testdata/corpus/`),
  the fixture set the app will be proven against as ingestion lands: a clean
  comma-delimited file, the European semicolon-delimiter/comma-decimal trap, a
  tab-delimited file, a whitespace-aligned `.txt`, a pipe-delimited file, a file with
  a comma-containing value quoted inside a field, and a file with an embedded
  newline quoted inside a field. Each ships with a `.expected.json` describing
  exactly what a correct open should infer. There is nothing to see in the app yet —
  these are the answer key the CSV reader will be graded against once it lands.

### Fixed
- The app (`glyde-app`) now builds on Linux again. It was configured in a way that
  left its windowing layer with no display-server backend on Linux, so it failed to
  compile there at all — which also meant the planned Linux download could never be
  produced. It now supports **both X11 and Wayland**: a single Linux build runs
  under either, choosing automatically at startup. macOS and Windows are unaffected.
  The Linux "does it still compile and lint?" check has been switched back on in CI
  so this can't regress unnoticed.
- The two internal crates that make up the app (`glyde-core`, the engine, and
  `glyde-app`, the window you actually run) are now explicitly marked as
  "not published to crates.io", matching the third internal crate
  (`glyde-devtools`) that already was. This has no effect on using the app —
  it only prevents an internal build tool from ever being accidentally
  published as a public library.
- The app now writes a log file every time it runs, in the standard per-OS app-data
  location (e.g. `~/.local/share/Glyde/logs` on Linux, `~/Library/Application
  Support/Glyde/logs` on macOS, `%LOCALAPPDATA%\Glyde\logs` on Windows), in addition
  to printing to the console. There is nothing to see in the app itself yet — this is
  the foundation so that, once real features land, a bug report can include one log
  file that explains what happened, per `docs/SPEC.md` §6.
- Internal groundwork: the engine now has a single, shared way to report a failure
  (a malformed file, an unreadable path, and — as more of the app lands — every other
  kind of failure) instead of each part inventing its own. There is nothing to see in
  the app yet; this is what makes the next features able to fail loudly and clearly
  instead of silently or with a crash, per `docs/ARCHITECTURE.md` §Error philosophy.

- Internal groundwork: the torture-corpus loader and its `open()`-vs-expectation
  comparison harness (`docs/ROADMAP.md` M1). This is the machinery that will let every
  future PR verify a file opens correctly against `testdata/corpus/<name>.expected.json`
  — nothing to see in the app yet, and the corpus itself is still empty (the actual
  torture files land in the next few PRs, per `docs/QUALITY.md` §1). A test asserting
  all 56 corpus cases are present is committed but intentionally skipped until the last
  batch of files lands.

### Assumptions made (maintainer: veto by testing)
- Encoding inference (corpus cases 8, 9, 12) needed a judgment call
  `docs/SPEC.md` §1.2.1 doesn't spell out: how much invalid-byte corruption
  should still read as "UTF-8 with a few bad bytes" versus "this is actually
  a different single-byte encoding"? I used a 1% invalid-byte-density
  threshold over the bounded head sample (documented alongside the code) —
  it comfortably separates case 12's one stray byte (~0.4% of the file) from
  cases 8/9's genuinely Windows-1252 content (>1%). Above that threshold the
  sample goes to `chardetng` (the heuristic `docs/ARCHITECTURE.md` names for
  this step), but its guess is clamped to Windows-1252 whenever it lands
  outside Glyde's v1-frozen encoding set (UTF-8/UTF-16/Latin-1/Windows-1252
  per SPEC §1.2.1): on the short, mostly-ASCII case-8 fixture, chardetng's
  raw guess is "Big5" — three high bytes happen to look like a valid
  two-byte CJK sequence when there are only six data rows of evidence to
  weigh against it — and Glyde has no Big5 decoder to route that to. Both
  the density threshold and the out-of-scope clamp are new decisions this
  PR introduces rather than something SPEC.md dictates; worth a veto before
  more of M2 builds on this function's exact boundary.
- Corpus case 47's three boolean columns (`flag_lower`, `flag_numeric`,
  `flag_upper`) turned out **not** to be the same boolean sequence spelled
  three ways: `flag_numeric` (`0,1,0,1`) is the logical inverse of
  `flag_lower`/`flag_upper` (`true/false/true/false`,
  `TRUE/FALSE/TRUE/FALSE`) in the committed fixture. The new `Series`-model
  test asserts each column's actual values rather than cross-column
  equality. Worth checking whether the fixture's numeric column was meant
  to mirror the other two and drifted — nothing in `docs/QUALITY.md` §1's
  one-line description of case 47 requires them to match, so this is a
  flag, not a fix.
- The Welch golden tests are written against a new `glyde_core::dsp::welch`
  API this PR also stubs in (`WelchConfig`, `Psd`, `default_segment_length()`,
  `welch()`, `welch_segmented()`), plus two small supporting modules,
  `glyde_core::dsp::window` (`Window` enum, `coefficients()`, `mean_square()`)
  and `glyde_core::dsp::detrend` (`Detrend` enum, `apply()`) — matching
  `docs/ARCHITECTURE.md`'s planned `dsp/welch.rs`, `dsp/window.rs`,
  `dsp/detrend.rs` file layout. Every function body is `todo!()`, no algorithm
  is implemented, and every test is `#[ignore]`d so CI stays green. This is
  test-first scaffolding, not a design decision on the final API:
  `docs/ROADMAP.md` M5 is free to reshape the function signatures as long as
  it keeps satisfying what each golden test asserts. Worth a veto if the shape
  (e.g. `welch_segmented()` taking `&[&[f64]]` rather than a richer segment
  type, or `overlap` as a bare `f64` fraction) looks like the wrong direction
  before M5 commits to it.
- The decimation golden tests are written against a `glyde_core::dsp::decimation`
  API this PR also stubs in (`Bucket`, `PYRAMID_FACTOR = 8`, `build_pyramid()`,
  `decimate_viewport()`) so the tests compile — every function body is
  `todo!()`, no algorithm is implemented, and every test is `#[ignore]`d so CI
  stays green. This is test-first scaffolding, not a design decision on the
  final API: `docs/ROADMAP.md` M3 is free to reshape the function signatures
  as long as it keeps satisfying what each golden test asserts. Worth a veto
  if the shape (e.g. `i128` tick timestamps, one `Vec<Bucket>` per pyramid
  level) looks like the wrong direction before M3 commits to it.
- Corpus cases 53–56 (Parquet) record `"encoding": "n/a"` rather than an
  `encoding_rs` canonical name, since Parquet is a self-describing binary
  format with no text-encoding concept to infer — the corpus README already
  documents `delimiter`/`decimal_separator` as `null` "for formats without a
  delimiter concept (e.g. Parquet)" but was silent on `encoding`, which is
  the one field in `OpenSummary` with no `Option` wrapper. `"n/a"` was the
  smallest change that doesn't force the field optional workspace-wide for
  four cases; worth a veto since it's a new convention, not one already in
  the schema.
- Corpus cases 53–56 record `"timestamp_format": "parquet_timestamp"`, a new
  vocabulary entry (alongside `iso8601`, `epoch_ms`, etc. from cases 24–42)
  standing for "read directly from the column's native Arrow/Parquet
  timestamp type, no text parsing involved" — there's no format-string
  ambiguity to name for a typed column, unlike the CSV formats it sits
  alongside.
- Case 54 ("Parquet with nulls") keeps `row_count: 6` and `skipped_row_count:
  0` with the two null values still counted as present rows — consistent
  with how CSV `NaN` runs (case 43) are treated: a missing *value* is a
  flagged anomaly within a row (`docs/ROADMAP.md` M7: "Parquet nulls →
  gaps" refers to a plotted discontinuity, not a dropped row), not a
  structural reason to skip the row.
- Case 55 ("partitioned Parquet directory") uses two Hive-style
  `date=YYYY-MM-DD/` partitions, three rows each, one calendar-day apart —
  large enough for the combined timestamp gap between partitions to clear
  the ×10-median threshold (`docs/SPEC.md` §2.2), so it's recorded as
  `sampling_class: "segmented_uniform"` with `gap_count: 1`, the same shape
  as CSV case 40's three-bursts case rather than a from-scratch convention.
- Corpus cases 43–52 all record `row_count` equal to every data row present,
  with `skipped_row_count: 0` — per `docs/SPEC.md` §1.3, `NaN`/missing values
  and out-of-range/mixed-type cell values are preserved as flagged anomalies
  within a row, not reasons to drop the whole row (`skipped_row_count` is
  reserved for structural problems like wrong field count or a truncated
  tail, per cases 21/22). This differs from how `skipped_row_count` is used
  elsewhere in the corpus, so it's worth an explicit veto.
- Case 46 ("mixed numeric/string in one column") assumes the eventual dtype
  inference falls back the whole column to `string`/categorical rather than
  parsing the numeric-looking cells and dropping/flagging the non-numeric
  ones — per `docs/SPEC.md` §1.4's "never upcast silently in a way that
  loses precision" and Golden Rule 1 ("never degrade the raw data"), turning
  `"ERR"`/`"OK"` into missing values would silently discard what the source
  file actually says. No dtype field exists in the `.expected.json` schema
  yet to assert this directly (same gap noted for cases 36/37 previously),
  so this is an assumption about future behavior, not something this PR's
  test enforces.
- Case 49 ("sparse markers") is a 9-row file rather than literally "one
  sample every N thousand" (`docs/QUALITY.md` §1) — the corpus favors small,
  hand-readable fixtures (see the existing 6-56 row cases), and large-N
  sparsity is already covered separately by the `criterion` benches and the
  `glyde-devtools` synthetic-fixture generator (`docs/ROADMAP.md` M3). This
  file exists to pin the *shape* (a marker column that's empty almost
  everywhere with rare events), not the scale.
- Case 50 (`i64` beyond 2⁵³) uses `9007199254740993` (2⁵³+1, the smallest
  integer that loses precision when rounded to `f64`) and `i64::MAX`, to
  bound both ends of the range `docs/SPEC.md` §1.4 says must be flagged
  rather than silently narrowed.
- Corpus cases 24–42 invent a `timestamp_format` vocabulary (no format names
  existed yet beyond the three examples in `testdata/corpus/README.md`):
  `iso8601`, `iso8601_naive`, `dd_mm_yyyy`, `mm_dd_yyyy`, `epoch_s`, `epoch_ms`,
  `epoch_us`, `epoch_ns`, `excel_serial`, `labview_epoch`. These are the labels
  a correct reader will report once time-index inference lands (M2); veto any
  name now, before the inference code depends on them.
- Corpus case 28 (fully ambiguous `01/02/2026` dates) records `dd_mm_yyyy` per
  `docs/SPEC.md` §2.1's stated ISO-leaning default. The "low confidence →
  expanded inference bar" half of that case can't be expressed here — the
  answer-key schema has no confidence field — so it's deferred to the UI work
  in M4.
- Corpus case 34 (LabVIEW epoch) uses an approximate 1904-epoch second count for
  2026 (~122 years × 365.25 days); the arithmetic was not verified against a
  reference implementation, since only the *shape* of a LabVIEW-epoch value
  matters for this fixture, not the exact real-world instant it names.
- Corpus cases 36 (non-monotonic) and 37 (duplicate timestamps) are both
  recorded as `sampling_class: "uniform"`, because the answer-key schema has no
  monotonicity or duplicate-count field: a single reversed or repeated interval
  doesn't move a robust (MAD-based) jitter statistic past the 1% threshold. The
  non-monotonic/duplicate *flagging* `docs/SPEC.md` §2.1 requires isn't
  observable through this schema at all yet — arguably a schema gap worth its
  own issue once the real time-inference code needs to assert it.
- Corpus case 39 (irregular event log) is shaped so exactly one interval (24 s
  vs. a 2 s median) exceeds the ×10 gap threshold (`gap_count: 1`) while the
  segment as a whole is non-uniform enough to fail the "uniform within segments"
  requirement, landing on `irregular` per `docs/SPEC.md` §2.2. Case 40 (three
  bursts) matches `docs/QUALITY.md` §1's explicit "→ SegmentedUniform, 2 gaps"
  wording.
- All nineteen cases use plain `utf-8` / `,` / `.` for encoding/delimiter/
  decimal — this batch exercises time-column inference only, not delimiter or
  encoding detection (those are cases 1–13).
- Corpus case 8 ("Latin-1 header") is written using only bytes in the
  0xA0–0xFF range (`°`, `µ`, `²`), which are byte-identical between true
  ISO-8859-1 and Windows-1252, and its `.expected.json` records `"encoding":
  "windows-1252"` rather than an ISO-8859-1-specific label. `encoding_rs`
  (the crate `docs/SPEC.md` §1.2.1 names for encoding inference) has no
  separate ISO-8859-1 decoder — the WHATWG standard it implements aliases
  that label to windows-1252 — so this is what a correct reader will actually
  report once ingestion lands. Case 9 is the one that exercises the
  0x80–0x9F range (smart quotes, em dash) where the two encodings diverge.
- Corpus case 12 ("invalid byte sequences mid-file") assumes the eventual CSV
  reader replaces individual invalid bytes with U+FFFD in place (per
  `docs/SPEC.md` §1.2.1) rather than dropping the whole row, so its
  `row_count` is 6 and `skipped_row_count` is 0 — the malformed byte sits
  inside one field's value, not on a delimiter, so row structure survives.
- The `<name>.expected.json` schema (`encoding`, `delimiter`, `decimal_separator`,
  `time_column`, `timestamp_format`, `row_count`, `skipped_row_count`,
  `sampling_class`, `gap_count`) is my reading of `docs/QUALITY.md` §1's one-sentence
  description ("inferred encoding/delimiter/decimal/time column/format, row count,
  skipped-row count, sampling class, gap count") into concrete field names and types.
  No per-field confidence score is included yet — `docs/SPEC.md` tracks confidence for
  the *inference bar* (M4), and QUALITY.md's own corpus description doesn't ask for it
  in the expectation file, so I left it out rather than inventing a second use for the
  same data ahead of need. Every future corpus-case PR writes against this schema, so
  it is worth the maintainer's veto now rather than after 56 files depend on it.
- The comparison harness that will diff a real `open()` against a corpus case's
  `.expected.json` is stubbed behind an unused `corpus-open-compare` Cargo feature on
  `glyde-core`, rather than written against real code, because the `Reader` trait and
  `open()` entry point don't exist yet (that's M2). Only the schema, the file-pairing
  logic, and the comparison function itself (`compare()`) are implemented and tested
  today; wiring it to a real `open()` call is deferred to whichever M2 PR adds ingestion.
- Corpus case 4 (whitespace-aligned `.txt`) records its `delimiter` as a single
  space (`" "`) in `.expected.json`, standing in for "one or more whitespace
  characters" rather than a literal single-space separator — no format-specific
  delimiter vocabulary is defined yet.
- Corpus case 7's quoted field spans a physical newline inside the file, so its
  `row_count` (6) is *lower* than a naive line count (8) — this is intentional: a
  correct CSV reader must treat the quoted newline as part of one field, not as a
  new row. Recorded here since it's easy to misread as an error at a glance.
- The app-data location is resolved as `directories::ProjectDirs::from("com", "glyde",
  "Glyde")`. Neither `docs/SPEC.md` nor `docs/ARCHITECTURE.md` specifies the exact
  qualifier/organization/application strings, so I picked a conventional
  reverse-DNS-style identifier. This only affects where the log folder lives on disk;
  it is free to change before release without any user-visible consequence.
- Log files rotate daily (`glyde.log.<date>`) with no retention/pruning yet. Retention
  policy isn't specified anywhere in scope; I judged unbounded daily files
  acceptable for now given how small a log file is expected to be, versus the risk of
  guessing a deletion policy that silently discards evidence a bug report might need.
- The shared error type only has one kind of failure so far (a file that can't be
  read). `docs/ARCHITECTURE.md` doesn't enumerate the full list up front — more kinds
  (bad encoding, unsupported format, and so on) are added alongside the feature that
  can actually produce them, so the error type never claims to handle a failure no
  code path yet raises.
- The app-boundary test (proving a failure from the engine surfaces correctly to the
  app) lives on its own next to `main.rs` rather than inside a real feature, since no
  feature calls into the engine yet — File→Open lands in M2. It will move once there
  is a real call site to attach it to.
- Corpus cases 18 (single-column file) and 23 (empty file) are QUALITY.md §1's two
  required-failure cases ("must fail with a clear message, not a crash"), but the
  existing `.expected.json` schema (`OpenSummary`) only had a shape for a *successful*
  open — every field mandatory, no way to say "must error." I extended the corpus
  loader's schema to an `ExpectedOutcome` enum: the existing `OpenSummary` shape for
  the 21 success cases, plus a new `{ "error": "<message>" }` shape for these two. The
  `error` string is a human-readable message for the maintainer to recognize, not
  something a future test pattern-matches against — no error taxonomy exists yet
  (`GlydeError` has one variant, `Io`), and inventing one now, before the CSV reader
  that would raise it exists, would be guessing ahead of M2.
- Corpus case 15 (no header row) assumes headerless files get synthetic column names
  `column_0`, `column_1`, ... in source-column order. Neither `docs/SPEC.md` nor
  `docs/ARCHITECTURE.md` specifies a naming scheme for this case; this is the smallest,
  most predictable convention I could pick, and it only affects a fallback display
  name — please veto if you'd rather have something else (e.g. spreadsheet-style `A`,
  `B`, ...).
- Corpus case 14's five `#`-prefixed metadata-preamble lines are not counted in
  `skipped_row_count` — per `docs/SPEC.md` §1.2's header-detection rule, they are
  consumed while *locating* the header, not read as malformed data rows, so they are
  a different concept from the "wrong field count / unparseable / truncated" rows
  §1.3 says `skipped_row_count` tracks (exercised by cases 21 and 22 instead).
- Corpus case 19 (a file with exactly one data row) records `sampling_class` as
  `"uniform"`: with only one sample there is no interval to measure, so uniformity
  holds vacuously (there is nothing for it to violate) — the same reasoning that lets
  a single-sample series render at all per `docs/SPEC.md` §1.4.
- Corpus case 22's truncated final line has no value field at all (not just a
  truncated number), so it is unambiguously incomplete rather than a valid-but-short
  row; per `docs/SPEC.md` §1.3, which lists "truncated tails" alongside wrong-field-count
  rows as a `skipped_row_count` category, it counts as 1 skipped row, not 0.
