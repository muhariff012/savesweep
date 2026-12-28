//! SaveSweep core: queue, session limit, delays, log, and script builder.
//! No network, no password/cookie/token here.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    Indonesian,
    English,
}
impl Language {
    pub fn from_code(code: &str) -> Self {
        match code.to_ascii_lowercase().as_str() {
            "en" | "english" => Language::English,
            _ => Language::Indonesian,
        }
    }
    pub fn code(&self) -> &'static str {
        match self { Language::Indonesian => "id", Language::English => "en" }
    }
    fn t<'a>(&self, id: &'a str, en: &'a str) -> &'a str {
        match self { Language::Indonesian => id, Language::English => en }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub limit: usize,       // max unsaves per session
    pub delay_min_ms: u64,  // minimum delay between actions
    pub delay_max_ms: u64,  // maximum delay between actions
    pub dry_run: bool,      // preview only, clicks nothing
    pub language: Language, // UI/script language
}
impl Default for Settings {
    fn default() -> Self {
        Self { limit: 20, delay_min_ms: 2500, delay_max_ms: 4500, dry_run: true, language: Language::Indonesian }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        let l = self.language;
        if self.limit == 0 { return Err(l.t("Batas per sesi minimal 1.", "Session limit must be at least 1.").into()); }
        if self.limit > 100 { return Err(l.t("Batas per sesi maksimal 100 demi keamanan akun.", "Session limit is at most 100 for account safety.").into()); }
        if self.delay_min_ms < 1500 { return Err(l.t("Jeda minimum 1,5 detik agar tidak terlalu cepat.", "Minimum delay is 1.5 seconds so it is not too fast.").into()); }
        if self.delay_max_ms < self.delay_min_ms { return Err(l.t("Jeda maksimum harus >= jeda minimum.", "Maximum delay must be >= minimum delay.").into()); }
        if self.delay_max_ms > 30_000 { return Err(l.t("Jeda maksimum 30 detik.", "Maximum delay is 30 seconds.").into()); }
        Ok(())
    }
    /// Deterministic delay from a seed (for tests); the script uses random within this range.
    pub fn delay_for(&self, seed: u64) -> u64 {
        let span = self.delay_max_ms - self.delay_min_ms + 1;
        self.delay_min_ms + (seed.wrapping_mul(2654435761) >> 16) % span
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item { pub url: String, pub selected: bool }

/// Preview queue: the user pastes links and picks which ones to unsave.
#[derive(Default, Debug)]
pub struct Queue { pub items: Vec<Item> }
impl Queue {
    pub fn from_text(text: &str) -> Self {
        let mut items = Vec::new();
        for line in text.lines() {
            let u = line.trim();
            if u.is_empty() { continue; }
            if !items.iter().any(|i: &Item| i.url == u) {
                items.push(Item { url: u.to_string(), selected: true });
            }
        }
        Self { items }
    }
    pub fn selected_count(&self) -> usize { self.items.iter().filter(|i| i.selected).count() }
    /// Session plan: selected items, cut at the session limit.
    pub fn plan(&self, s: &Settings) -> Vec<String> {
        self.items.iter().filter(|i| i.selected).take(s.limit).map(|i| i.url.clone()).collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State { Idle, Preview, Running, Stopped, Done, Blocked }

#[derive(Debug)]
pub struct Session {
    pub settings: Settings,
    pub state: State,
    pub done: usize,
    pub log: Vec<LogEntry>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LogEntry { pub url: String, pub action: String }

impl Session {
    pub fn new(settings: Settings) -> Result<Self, String> {
        settings.validate()?;
        Ok(Self { settings, state: State::Idle, done: 0, log: Vec::new() })
    }
    pub fn preview(&mut self) { if self.state == State::Idle { self.state = State::Preview; } }
    /// Start only from preview and only with explicit confirmation.
    pub fn start(&mut self, confirmed: bool) -> Result<(), String> {
        let l = self.settings.language;
        if !confirmed { return Err(l.t("Centang konfirmasi dulu sebelum mulai.", "Tick the confirmation first before starting.").into()); }
        if self.state != State::Preview { return Err(l.t("Lihat pratinjau dulu sebelum mulai.", "Preview first before starting.").into()); }
        self.state = State::Running; Ok(())
    }
    pub fn stop(&mut self) { if self.state == State::Running { self.state = State::Stopped; } }
    pub fn block(&mut self, _reason: &str) { self.state = State::Blocked; }
    /// Record one result; returns false when the session must stop (limit reached).
    pub fn record(&mut self, url: &str) -> bool {
        if self.state != State::Running { return false; }
        let l = self.settings.language;
        let action = if self.settings.dry_run {
            l.t("pratinjau (tidak di-unsave)", "preview (not unsaved)")
        } else {
            l.t("di-unsave", "unsaved")
        };
        self.log.push(LogEntry { url: url.to_string(), action: action.into() });
        self.done += 1;
        if self.done >= self.settings.limit { self.state = State::Done; return false; }
        true
    }
    pub fn log_text(&self) -> String {
        self.log.iter().map(|e| format!("{}\t{}", e.action, e.url)).collect::<Vec<_>>().join("\n")
    }
}

/// Script the user runs themselves in their own logged-in Instagram tab.
/// Flow: (1) check the page really is the Saved page — if not, it finds the
/// profile link and opens the Saved page automatically, then asks the user
/// to paste the script once more there (a console script cannot survive a
/// page navigation); (2) on the Saved grid it opens posts one by one,
/// clicks the filled bookmark (Remove/Hapus), verifies it flipped to
/// Save/Simpan, closes the post, and moves to the next.
/// Controls: limit, delays, Stop button (acts immediately), an X button
/// that stops and removes the popup at once, warning/captcha detection,
/// dry-run, and log download. Never reads password/cookie/token.
/// Bar/log text follows the chosen language; Instagram aria-labels are
/// matched in both Indonesian and English regardless of that choice.
pub fn build_script(s: &Settings) -> String {
    let l = s.language;
    format!(r#"(async function saveSweep() {{
  const CFG = {{ limit: {limit}, min: {min}, max: {max}, dryRun: {dry} }};
  const T = {{ ready: '{ready}', stop: '{stop}', close: '{close}', done: '{done}',
    downloadLog: '{download_log}', blocked: '{blocked}',
    stoppedByUser: '{stopped_by_user}', stopping: '{stopping}',
    limitReached: '{limit_reached}', preview: '{preview}', unsaved: '{unsaved}',
    of: '{of}', notSavedPage: '{not_saved_page}', openingSaved: '{opening_saved}',
    pasteAgain: '{paste_again}', openSavedBtn: '{open_saved_btn}',
    cannotFindProfile: '{cannot_find_profile}', checkingSaved: '{checking_saved}',
    previewMode: '{preview_mode}', realMode: '{real_mode}',
    openingPost: '{opening_post}', noPosts: '{no_posts}', noMore: '{no_more}',
    iconNotFound: '{icon_not_found}', alreadyUnsaved: '{already_unsaved}',
    unverified: '{unverified}', logPreview: '{log_preview}',
    logUnsaved: '{log_unsaved}', logSkipped: '{log_skipped}', closeHint: '{close_hint}' }};
  if (window.__saveSweep) window.__saveSweep.close();
  const state = {{ stopped: false, finished: false }};
  const log = []; let count = 0;
  const bar = document.createElement('div');
  bar.id = 'savesweep-bar';
  bar.style.cssText = 'position:fixed;z-index:99999;left:16px;right:16px;bottom:16px;max-width:560px;background:#01796F;color:#fff;padding:12px 16px;border-radius:12px;font:14px/1.45 sans-serif;display:flex;gap:12px;align-items:center;box-shadow:0 8px 24px rgba(0,0,0,.35)';
  const statusEl = document.createElement('span');
  statusEl.id = 'ss-status'; statusEl.style.cssText = 'flex:1';
  statusEl.textContent = T.ready;
  const status = t => {{ statusEl.textContent = t; }};
  const btn = document.createElement('button'); btn.textContent = T.stop;
  btn.style.cssText = 'background:#fff;color:#01796F;border:0;border-radius:8px;padding:8px 14px;font-weight:700;cursor:pointer;min-height:40px';
  btn.onclick = () => {{
    if (state.finished) return;
    state.stopped = true; btn.disabled = true;
    btn.style.opacity = '0.6'; status(T.stopping);
  }};
  const closeBtn = document.createElement('button');
  closeBtn.textContent = '×'; closeBtn.title = T.close;
  closeBtn.setAttribute('aria-label', T.close);
  closeBtn.style.cssText = 'background:transparent;color:#fff;border:1px solid rgba(255,255,255,.7);border-radius:8px;width:40px;height:40px;font-size:20px;font-weight:700;cursor:pointer;flex:none';
  const close = () => {{ state.stopped = true; bar.remove(); window.__saveSweep = null; }};
  closeBtn.onclick = close;
  bar.append(statusEl, btn, closeBtn);
  document.body.appendChild(bar);
  window.__saveSweep = {{ close }};
  const sleep = async ms => {{
    const end = Date.now() + ms;
    while (Date.now() < end) {{
      if (state.stopped) return false;
      await new Promise(r => setTimeout(r, Math.min(100, end - Date.now())));
    }}
    return !state.stopped;
  }};
  const pageText = () => [...document.body.children]
    .filter(el => el.id !== 'savesweep-bar' && el.tagName !== 'SCRIPT' && el.tagName !== 'STYLE')
    .map(el => el.innerText || '').join('\n');
  const danger = () => /captcha|verify you are human|try again later|coba lagi nanti|action blocked|tindakan diblokir|we restrict/i.test(pageText());
  const finish = why => {{
    if (state.finished) return;
    state.finished = true; btn.disabled = true; btn.style.opacity = '0.6';
    status(T.done + ': ' + why + ' (' + count + ' ' + T.of + ' ' + CFG.limit + '). ' + T.closeHint);
    const blob = new Blob([log.join('\n')], {{ type: 'text/plain' }});
    const a = document.createElement('a'); a.href = URL.createObjectURL(blob);
    a.download = 'savesweep-log.txt'; a.textContent = T.downloadLog;
    a.style.cssText = 'color:#fff;font-weight:700;white-space:nowrap';
    bar.insertBefore(a, closeBtn);
  }};
  const waitFor = async (fn, timeoutMs) => {{
    const end = Date.now() + timeoutMs;
    while (Date.now() < end) {{
      if (state.stopped) return null;
      const v = fn(); if (v) return v;
      await sleep(250);
    }}
    return null;
  }};
  // Step 1: make sure this really is the Saved page.
  const isMock = ['127.0.0.1', 'localhost'].includes(location.hostname);
  const onSavedPage = isMock || /\/saved(\/|$)/.test(location.pathname);
  if (!onSavedPage) {{
    const reserved = ['explore', 'reels', 'direct', 'accounts', 'stories', 'p', 'reel'];
    let username = null;
    for (const a of document.querySelectorAll('nav a[href^="/"], header a[href^="/"]')) {{
      const m = (a.getAttribute('href') || '').match(/^\/([A-Za-z0-9._]+)\/$/);
      if (!m || reserved.includes(m[1])) continue;
      const img = a.querySelector('img');
      const alt = (img && img.getAttribute('alt') || '').toLowerCase();
      if (alt.includes('profile') || alt.includes('profil')) {{ username = m[1]; break; }}
      if (!username) username = m[1];
    }}
    if (!username) {{ finish(T.notSavedPage + ' ' + T.cannotFindProfile); return; }}
    status(T.notSavedPage + ' ' + T.openingSaved + ' ' + T.pasteAgain);
    const go = document.createElement('button'); go.textContent = T.openSavedBtn;
    go.style.cssText = btn.style.cssText;
    go.onclick = () => {{ location.assign('/' + username + '/saved/'); }};
    bar.insertBefore(go, btn);
    if (await sleep(4000)) location.assign('/' + username + '/saved/');
    return;
  }}
  // Step 2: on the Saved grid, unsave one by one.
  status(T.checkingSaved + ' ' + (CFG.dryRun ? T.previewMode : T.realMode));
  await sleep(800);
  const REMOVE = ['remove', 'hapus', 'remove from saved', 'hapus dari tersimpan', 'unsave', 'batal simpan'];
  const SAVE = ['save', 'simpan'];
  const labelOf = el => (el.getAttribute('aria-label') || '').trim().toLowerCase();
  const findBtn = (root, labels) => {{
    for (const el of root.querySelectorAll('svg[aria-label], button[aria-label], [role="button"][aria-label]')) {{
      if (labels.includes(labelOf(el))) {{
        return el.closest('button, [role="button"]') || el.parentElement;
      }}
    }}
    return null;
  }};
  const closePost = async () => {{
    const dlg = document.querySelector('[role="dialog"]');
    if (!dlg) return;
    const x = findBtn(document, ['close', 'tutup']);
    if (x) x.click();
    else document.dispatchEvent(new KeyboardEvent('keydown', {{ key: 'Escape', bubbles: true }}));
    await waitFor(() => !document.querySelector('[role="dialog"]'), 3000);
  }};
  const processed = new Set();
  let emptyRounds = 0;
  while (!state.stopped && count < CFG.limit) {{
    if (danger()) {{ finish(T.blocked); return; }}
    const links = [];
    const seen = new Set();
    for (const a of document.querySelectorAll('a[href*="/p/"], a[href*="/reel/"]')) {{
      const path = new URL(a.href).pathname;
      if (seen.has(path) || processed.has(path)) continue;
      const r = a.getBoundingClientRect();
      if (r.width < 40 || r.height < 40) continue;
      seen.add(path); links.push(a);
    }}
    if (!links.length) {{
      if (count === 0 && emptyRounds === 0) {{ finish(T.noPosts); return; }}
      if (emptyRounds >= 2) {{ finish(T.noMore); return; }}
      emptyRounds++;
      window.scrollTo(0, document.body.scrollHeight);
      if (!await sleep(2000)) break;
      continue;
    }}
    emptyRounds = 0;
    const link = links[0];
    const path = new URL(link.href).pathname;
    processed.add(path);
    const url = location.origin + path;
    status(T.openingPost + ' ' + (count + 1) + ' ' + T.of + ' ' + CFG.limit + '…');
    link.scrollIntoView({{ block: 'center' }});
    if (!await sleep(600)) break;
    link.click();
    const dialog = await waitFor(() => {{
      const d = document.querySelector('[role="dialog"]');
      return d && (findBtn(d, REMOVE) || findBtn(d, SAVE)) ? d : null;
    }}, 8000);
    if (state.stopped) break;
    if (!dialog) {{
      log.push(T.logSkipped + '\t' + url + '\t' + T.iconNotFound);
      status(T.iconNotFound);
      await closePost();
      if (!await sleep(1000)) break;
      continue;
    }}
    const removeBtn = findBtn(dialog, REMOVE);
    if (!removeBtn) {{
      log.push(T.logSkipped + '\t' + url + '\t' + T.alreadyUnsaved);
      status(T.alreadyUnsaved);
      await closePost();
      if (!await sleep(1000)) break;
      continue;
    }}
    if (CFG.dryRun) {{
      count++;
      log.push(T.logPreview + '\t' + url);
      status(T.preview + ' ' + count + ' ' + T.of + ' ' + CFG.limit + ' — ' + T.previewMode);
    }} else {{
      removeBtn.click();
      const flipped = await waitFor(() => {{
        const d = document.querySelector('[role="dialog"]');
        return d && findBtn(d, SAVE) && !findBtn(d, REMOVE) ? true : null;
      }}, 4000);
      count++;
      if (flipped) {{
        log.push(T.logUnsaved + '\t' + url);
        status(T.unsaved + ' ' + count + ' ' + T.of + ' ' + CFG.limit);
      }} else {{
        log.push(T.logSkipped + '\t' + url + '\t' + T.unverified);
        status(T.unverified + ' (' + count + ' ' + T.of + ' ' + CFG.limit + ')');
      }}
    }}
    await closePost();
    if (state.stopped) break;
    if (count < CFG.limit) {{
      if (!await sleep(CFG.min + Math.random() * (CFG.max - CFG.min))) break;
    }}
  }}
  finish(state.stopped ? T.stoppedByUser : T.limitReached);
}})();
"#,
        limit = s.limit, min = s.delay_min_ms, max = s.delay_max_ms,
        dry = if s.dry_run { "true" } else { "false" },
        ready = l.t("SaveSweep siap", "SaveSweep ready"),
        stop = l.t("Berhenti", "Stop"),
        close = l.t("Tutup popup SaveSweep", "Close SaveSweep popup"),
        done = l.t("Selesai", "Done"),
        download_log = l.t("Unduh log", "Download log"),
        blocked = l.t("berhenti otomatis: ada peringatan/captcha", "stopped automatically: warning/captcha detected"),
        stopped_by_user = l.t("dihentikan pengguna", "stopped by user"),
        stopping = l.t("Berhenti… sesi dihentikan, tidak ada klik lagi.", "Stopping… session halted, no more clicks."),
        limit_reached = l.t("batas sesi tercapai", "session limit reached"),
        preview = l.t("Pratinjau", "Preview"),
        unsaved = l.t("Terlepas", "Unsaved"),
        of = l.t("dari", "of"),
        not_saved_page = l.t("Ini bukan halaman Tersimpan.", "This is not the Saved page."),
        opening_saved = l.t("Membuka halaman Tersimpan kamu otomatis…", "Opening your Saved page automatically…"),
        paste_again = l.t("Setelah sampai di sana, tempel script ini sekali lagi lalu Enter. Tekan Berhenti atau × untuk batal.", "Once there, paste this script once more and press Enter. Press Stop or × to cancel."),
        open_saved_btn = l.t("Buka Tersimpan sekarang", "Open Saved now"),
        cannot_find_profile = l.t("Buka profil kamu → Tersimpan, lalu tempel script ini lagi.", "Open your profile → Saved, then paste this script again."),
        checking_saved = l.t("Halaman Tersimpan terdeteksi.", "Saved page detected."),
        preview_mode = l.t("Mode pratinjau: TIDAK ada yang di-unsave. Matikan pratinjau di aplikasi bila mau melepas sungguhan.", "Preview mode: NOTHING is unsaved. Turn preview off in the app to really unsave."),
        real_mode = l.t("Mode sungguhan: postingan dilepas satu persatu.", "Real mode: posts are unsaved one by one."),
        opening_post = l.t("Membuka postingan", "Opening post"),
        no_posts = l.t("tidak ada postingan tersimpan yang terlihat. Pastikan grid Tersimpan tampil, lalu tempel script lagi.", "no saved posts are visible. Make sure the Saved grid is showing, then paste the script again."),
        no_more = l.t("postingan tersimpan habis untuk sesi ini", "no more saved posts for this session"),
        icon_not_found = l.t("Ikon simpan tidak ditemukan, postingan dilewati…", "Save icon not found, skipping this post…"),
        already_unsaved = l.t("Postingan ini sudah tidak tersimpan, dilewati…", "This post is already unsaved, skipping…"),
        unverified = l.t("Sudah diklik tapi belum terverifikasi terlepas, cek manual postingan ini.", "Clicked but not verified as unsaved, check this post manually."),
        log_preview = l.t("pratinjau", "preview"),
        log_unsaved = l.t("di-unsave", "unsaved"),
        log_skipped = l.t("dilewati", "skipped"),
        close_hint = l.t("Unduh log bila perlu, lalu tekan × untuk menutup popup ini.", "Download the log if needed, then press × to close this popup."))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn default_aman() {
        let s = Settings::default();
        assert_eq!(s.limit, 20); assert!(s.dry_run); assert!(s.validate().is_ok());
        assert_eq!(s.language, Language::Indonesian);
    }
    #[test] fn batas_dan_jeda_divalidasi() {
        assert!(Settings { limit: 0, ..Default::default() }.validate().is_err());
        assert!(Settings { limit: 101, ..Default::default() }.validate().is_err());
        assert!(Settings { delay_min_ms: 100, ..Default::default() }.validate().is_err());
        assert!(Settings { delay_min_ms: 5000, delay_max_ms: 4000, ..Default::default() }.validate().is_err());
    }
    #[test] fn jeda_dalam_rentang() {
        let s = Settings::default();
        for seed in 0..1000 { let d = s.delay_for(seed); assert!(d >= 2500 && d <= 4500); }
    }
    #[test] fn antrean_dedup_dan_rencana_dipotong_batas() {
        let q = Queue::from_text("https://x/1\nhttps://x/1\n\nhttps://x/2\nhttps://x/3");
        assert_eq!(q.items.len(), 3);
        let s = Settings { limit: 2, ..Default::default() };
        assert_eq!(q.plan(&s).len(), 2);
    }
    #[test] fn harus_pratinjau_dan_konfirmasi() {
        let mut ses = Session::new(Settings::default()).unwrap();
        assert!(ses.start(true).is_err());
        ses.preview();
        assert!(ses.start(false).is_err());
        assert!(ses.start(true).is_ok());
    }
    #[test] fn berhenti_dan_batas_sesi() {
        let mut ses = Session::new(Settings { limit: 2, dry_run: false, ..Default::default() }).unwrap();
        ses.preview(); ses.start(true).unwrap();
        assert!(ses.record("https://x/1"));
        assert!(!ses.record("https://x/2"));
        assert_eq!(ses.state, State::Done);
        assert!(ses.log_text().contains("di-unsave\thttps://x/1"));
    }
    #[test] fn dry_run_tidak_mengklaim_unsave() {
        let mut ses = Session::new(Settings::default()).unwrap();
        ses.preview(); ses.start(true).unwrap(); ses.record("https://x/1");
        assert!(ses.log_text().contains("pratinjau"));
    }
    #[test] fn script_berisi_pengaman() {
        let js = build_script(&Settings::default());
        for needle in ["Berhenti", "captcha", "dryRun: true", "limit: 20", "savesweep-log.txt", "SaveSweep siap",
                       "Tutup popup SaveSweep", "Ini bukan halaman Tersimpan", "/saved/",
                       "a[href*=\"/p/\"]", "savesweep-bar", "state.stopped = true"] {
            assert!(js.contains(needle), "hilang: {needle}");
        }
        assert!(!js.to_lowercase().contains("password"));
        assert!(!js.to_lowercase().contains("cookie"));
    }
    #[test] fn script_berhenti_dan_x_menghentikan_popup() {
        let js = build_script(&Settings { dry_run: false, ..Default::default() });
        // Stop acts immediately with visible feedback, X removes the popup.
        assert!(js.contains("status(T.stopping)"));
        assert!(js.contains("bar.remove()"));
        assert!(js.contains("closeBtn.textContent = '×'"));
        // Saved-page check + auto-open + one-by-one grid flow.
        assert!(js.contains("onSavedPage"));
        assert!(js.contains("location.assign('/' + username + '/saved/')"));
        assert!(js.contains("processed.add(path)"));
        assert!(js.contains("dryRun: false"));
    }

    #[test] fn bahasa_dari_kode() {
        assert_eq!(Language::from_code("en"), Language::English);
        assert_eq!(Language::from_code("EN"), Language::English);
        assert_eq!(Language::from_code("id"), Language::Indonesian);
        assert_eq!(Language::from_code("xx"), Language::Indonesian);
        assert_eq!(Language::English.code(), "en");
    }
    #[test] fn script_english_berbahasa_inggris_tapi_label_instagram_dua_bahasa() {
        let s = Settings { language: Language::English, ..Default::default() };
        let js = build_script(&s);
        for needle in ["SaveSweep ready", "'Stop'", "Download log", "session limit reached",
                       "Save icon not found", "'remove'", "'hapus'", "Close SaveSweep popup",
                       "This is not the Saved page", "'close'", "'tutup'"] {
            assert!(js.contains(needle), "missing: {needle}");
        }
        assert!(!js.contains("Berhenti"));
    }
    #[test] fn pesan_dan_log_mengikuti_bahasa() {
        let s = Settings { limit: 0, language: Language::English, ..Default::default() };
        assert!(s.validate().unwrap_err().contains("Session limit"));
        let mut ses = Session::new(Settings { language: Language::English, ..Default::default() }).unwrap();
        ses.preview(); ses.start(true).unwrap(); ses.record("https://x/1");
        assert!(ses.log_text().contains("preview (not unsaved)"));
    }
}
