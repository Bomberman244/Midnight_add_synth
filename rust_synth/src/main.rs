use add_synth::Midnight;
use nih_plug::prelude::*;

fn main() {
    #[cfg(target_os = "windows")]
    start_plugin_windows();

    #[cfg(target_os = "linux")]
    start_plugin_linux();
}

#[allow(unused)]
fn start_plugin_windows() {
    nih_export_standalone_with_args::<Midnight, _>([
        "midnight".to_string(),
        "--backend".to_string(),
        "wasapi".to_string(),
        "--sample-rate".to_string(),
        "44100".to_string(),
        "--period-size".to_string(),
        "970".to_string(), // common 10ms-ish block at 44.1k
    ]);
}

#[allow(unused)]
fn start_plugin_linux() {
    nih_export_standalone::<Midnight>();
}
