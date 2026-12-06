pub mod dns;
pub mod info;
pub mod ping;
pub mod speed;
pub mod trace;

/// One HTTP agent for everything (short timeouts so nothing hangs the UI).
pub fn agent(timeout_secs: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(timeout_secs)))
        .user_agent("WainHub/0.1 (+https://github.com/YahGoFile/bpz-hub)")
        .http_status_as_error(false)
        .build()
        .into()
}
