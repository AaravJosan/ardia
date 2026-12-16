use super::*;

#[test]
fn system_voice_processing_is_enabled_on_macos_only_and_a_switch_can_turn_it_off() {
    let args = LaunchOptions::new("/tmp/x").to_args();
    assert_eq!(
        enabled_features(&args).contains(&SYSTEM_VOICE_PROCESSING.to_owned()),
        cfg!(target_os = "macos"),
        "{args:?}"
    );
    let mut options = LaunchOptions::new("/tmp/x");
    options.extra_switches = strings(&["--disable-features=EnforceSystemEchoCancellation"]);
    let args = options.to_args();
    assert!(
        disabled_features(&args).contains(&SYSTEM_VOICE_PROCESSING.to_owned()),
        "{args:?}"
    );
    assert!(
        !enabled_features(&args).contains(&SYSTEM_VOICE_PROCESSING.to_owned()),
        "{args:?}"
    );
}
