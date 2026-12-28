//! SaveSweep core: session limit, delays, and log. Android popup logic
//! lives in android-native/; there is no script for the user to copy.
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
    /// Speed slider used by the Android control screen: step 0 is the
    /// fastest allowed (1.5-3.5s), step 13 the slowest (8-10s). The real
    /// delay is random inside the range so it does not look robotic.
    pub fn delay_range_for_speed(step: u32) -> (u64, u64) {
        let min = 1500 + u64::from(step.min(13)) * 500;
        (min, min + 2000)
    }
    /// Deterministic delay from a seed (for tests); the script uses random within this range.
    pub fn delay_for(&self, seed: u64) -> u64 {
        let span = self.delay_max_ms - self.delay_min_ms + 1;
        self.delay_min_ms + (seed.wrapping_mul(2654435761) >> 16) % span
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
    #[test] fn kecepatan_slider_aman() {
        assert_eq!(Settings::delay_range_for_speed(0), (1500, 3500));
        assert_eq!(Settings::delay_range_for_speed(2), (2500, 4500));
        assert_eq!(Settings::delay_range_for_speed(13), (8000, 10000));
        assert_eq!(Settings::delay_range_for_speed(99), (8000, 10000));
    }
    #[test] fn bahasa_dari_kode() {
        assert_eq!(Language::from_code("en"), Language::English);
        assert_eq!(Language::from_code("EN"), Language::English);
        assert_eq!(Language::from_code("id"), Language::Indonesian);
        assert_eq!(Language::from_code("xx"), Language::Indonesian);
        assert_eq!(Language::English.code(), "en");
    }
    #[test] fn pesan_dan_log_mengikuti_bahasa() {
        let s = Settings { limit: 0, language: Language::English, ..Default::default() };
        assert!(s.validate().unwrap_err().contains("Session limit"));
        let mut ses = Session::new(Settings { language: Language::English, ..Default::default() }).unwrap();
        ses.preview(); ses.start(true).unwrap(); ses.record("https://x/1");
        assert!(ses.log_text().contains("preview (not unsaved)"));
    }
}
