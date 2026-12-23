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

/// Script the user runs themselves on their own Instagram Saved page.
/// Controls: limit, delays, Stop button, warning/captcha detection,
/// dry-run, and log download. Never reads password/cookie/token.
/// Bar/log text follows the chosen language; Instagram aria-labels are
/// matched in both Indonesian and English regardless of that choice.
pub fn build_script(s: &Settings) -> String {
    let l = s.language;
    format!(r#"(async function saveSweep() {{
  const CFG = {{ limit: {limit}, min: {min}, max: {max}, dryRun: {dry} }};
  const T = {{ ready: '{ready}', stop: '{stop}', done: '{done}', downloadLog: '{download_log}',
    blocked: '{blocked}', lastPost: '{last_post}', stoppedByUser: '{stopped_by_user}',
    limitReached: '{limit_reached}', preview: '{preview}', unsaved: '{unsaved}',
    of: '{of}', iconNotFound: '{icon_not_found}',
    logPreview: '{log_preview}', logUnsaved: '{log_unsaved}' }};
  const delay = ms => new Promise(r => setTimeout(r, ms));
  const log = []; let count = 0, stopped = false;
  const bar = document.createElement('div');
  bar.style.cssText = 'position:fixed;z-index:99999;left:16px;bottom:16px;background:#01796F;color:#fff;padding:12px 16px;border-radius:12px;font:14px sans-serif;display:flex;gap:12px;align-items:center';
  bar.innerHTML = '<span id="ss-status">' + T.ready + '</span>';
  const btn = document.createElement('button'); btn.textContent = T.stop;
  btn.style.cssText = 'background:#fff;color:#01796F;border:0;border-radius:8px;padding:8px 14px;font-weight:700;cursor:pointer';
  btn.onclick = () => {{ stopped = true; }};
  bar.appendChild(btn); document.body.appendChild(bar);
  const status = t => {{ document.getElementById('ss-status').textContent = t; }};
  const danger = () => /captcha|verify you are human|try again later|coba lagi nanti|action blocked|tindakan diblokir|we restrict/i.test(document.body.innerText || '');
  const finish = why => {{
    status(T.done + ': ' + why + ' (' + count + ')');
    const blob = new Blob([log.join('\n')], {{ type: 'text/plain' }});
    const a = document.createElement('a'); a.href = URL.createObjectURL(blob);
    a.download = 'savesweep-log.txt'; a.textContent = T.downloadLog;
    a.style.cssText = 'color:#fff;font-weight:700'; bar.appendChild(a);
  }};
  while (!stopped && count < CFG.limit) {{
    if (danger()) {{ finish(T.blocked); return; }}
    const dialog = document.querySelector('[role="dialog"]') || document.body;
    let saveBtn = null;
    for (const svg of dialog.querySelectorAll('svg')) {{
      const label = (svg.getAttribute('aria-label') || '').toLowerCase();
      if (['remove','hapus','saved','tersimpan','unsave','batal simpan'].includes(label)) {{
        saveBtn = svg.closest('button, [role="button"]') || svg.parentElement; break;
      }}
    }}
    if (!saveBtn) {{
      const share = dialog.querySelector('svg[aria-label*="Share"], svg[aria-label*="Bagikan"]');
      const row = share && (share.closest('section') || share.parentElement?.parentElement?.parentElement);
      const buttons = row ? row.querySelectorAll('button, [role="button"]') : [];
      if (buttons.length >= 4) saveBtn = buttons[buttons.length - 1];
    }}
    if (saveBtn) {{
      if (!CFG.dryRun) saveBtn.click();
      count++; log.push((CFG.dryRun ? T.logPreview : T.logUnsaved) + '\t' + location.href);
      status((CFG.dryRun ? T.preview : T.unsaved) + ' ' + count + ' ' + T.of + ' ' + CFG.limit);
    }} else status(T.iconNotFound);
    await delay(CFG.min + Math.random() * (CFG.max - CFG.min));
    let nextBtn = null;
    for (const b of document.querySelectorAll('button, [role="button"]')) {{
      const r = b.getBoundingClientRect();
      if (r.width > 20 && r.width < 80 && r.height > 20 && r.height < 80 &&
          r.left > innerWidth * 0.5 && r.top > innerHeight * 0.3 && r.top < innerHeight * 0.7 && r.top > 100) {{ nextBtn = b; break; }}
    }}
    if (!nextBtn) {{ finish(T.lastPost); return; }}
    nextBtn.click(); await delay(2000);
  }}
  finish(stopped ? T.stoppedByUser : T.limitReached);
}})();
"#,
        limit = s.limit, min = s.delay_min_ms, max = s.delay_max_ms,
        dry = if s.dry_run { "true" } else { "false" },
        ready = l.t("SaveSweep siap", "SaveSweep ready"),
        stop = l.t("Berhenti", "Stop"),
        done = l.t("Selesai", "Done"),
        download_log = l.t("Unduh log", "Download log"),
        blocked = l.t("berhenti otomatis: ada peringatan/captcha", "stopped automatically: warning/captcha detected"),
        last_post = l.t("postingan terakhir", "last post"),
        stopped_by_user = l.t("dihentikan pengguna", "stopped by user"),
        limit_reached = l.t("batas sesi tercapai", "session limit reached"),
        preview = l.t("Pratinjau", "Preview"),
        unsaved = l.t("Terlepas", "Unsaved"),
        of = l.t("dari", "of"),
        icon_not_found = l.t("Ikon simpan tidak ditemukan, lanjut…", "Save icon not found, moving on…"),
        log_preview = l.t("pratinjau", "preview"),
        log_unsaved = l.t("di-unsave", "unsaved"))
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
        for needle in ["Berhenti", "captcha", "dryRun: true", "limit: 20", "savesweep-log.txt", "SaveSweep siap"] {
            assert!(js.contains(needle), "hilang: {needle}");
        }
        assert!(!js.to_lowercase().contains("password"));
        assert!(!js.to_lowercase().contains("cookie"));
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
                       "Save icon not found", "'remove'", "'hapus'", "'tersimpan'", "\"Share\"", "\"Bagikan\""] {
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
