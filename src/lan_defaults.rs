use hbb_common::config;

const ID_SERVER: &str = "192.168.5.9:21116";
const RELAY_SERVER: &str = "192.168.5.9:21117";
const SERVER_KEY: &str = "uWykwdx6uRCGA2FB8m5dd4Yl25yV6ARTCtYf7lXoU7w=";

// DEFAULT_*, not OVERWRITE_*: everything below stays visible and editable in the UI.
pub(crate) fn apply() {
    config::DEFAULT_SETTINGS.write().unwrap().extend([
        ("custom-rendezvous-server".to_owned(), ID_SERVER.to_owned()),
        ("relay-server".to_owned(), RELAY_SERVER.to_owned()),
        ("key".to_owned(), SERVER_KEY.to_owned()),
        ("direct-server".to_owned(), "Y".to_owned()),
    ]);
    config::DEFAULT_LOCAL_SETTINGS.write().unwrap().extend([
        ("enable-udp-punch".to_owned(), "Y".to_owned()),
        ("enable-ipv6-punch".to_owned(), "Y".to_owned()),
        ("enable-check-update".to_owned(), "N".to_owned()),
        ("show-scam-warning".to_owned(), "N".to_owned()),
    ]);
}
