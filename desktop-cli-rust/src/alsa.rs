use std::os::raw::c_int;

extern "C" {
    fn musicwifi_silence_alsa_errors() -> c_int;
}

pub fn silence_errors() {
    let result = unsafe { musicwifi_silence_alsa_errors() };
    if result != 0 {
        eprintln!(
            "musicwifi-cli: failed to silence ALSA errors: {result}"
        );
    }
}
