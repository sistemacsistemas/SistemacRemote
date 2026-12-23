use base::config::keys;
use hbb_common::config;

pub const APP_NAME: &str = "SistemacRemote";

const RENDEZVOUS_SERVER: &str = match option_env!("SISTEMAC_RENDEZVOUS_SERVER") {
    Some(s) => s,
    None => "129.212.134.64",
};

const RELAY_SERVER: &str = match option_env!("SISTEMAC_RELAY_SERVER") {
    Some(s) => s,
    None => RENDEZVOUS_SERVER,
};

const KEY: &str = match option_env!("SISTEMAC_KEY") {
    Some(s) => s,
    None => "Lss7y8O+PDJNhSlqnlNTF2HpI+o+vzQlTQy9fftwqsQ=",
};

pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();
    let mut settings = config::OVERWRITE_SETTINGS.write().unwrap();
    for (k, v) in [
        (keys::OPTION_CUSTOM_RENDEZVOUS_SERVER, RENDEZVOUS_SERVER),
        (keys::OPTION_RELAY_SERVER, RELAY_SERVER),
        (keys::OPTION_KEY, KEY),
    ] {
        settings.insert(k.to_owned(), v.to_owned());
    }
    drop(settings);
    // Sem senha fixa na máquina, só entra quem for aceito na janela de confirmação.
    config::DEFAULT_SETTINGS.write().unwrap().insert(
        keys::OPTION_VERIFICATION_METHOD.to_owned(),
        "use-permanent-password".to_owned(),
    );
    config::BUILTIN_SETTINGS
        .write()
        .unwrap()
        .insert(keys::OPTION_HIDE_SERVER_SETTINGS.to_owned(), "Y".to_owned());
}
