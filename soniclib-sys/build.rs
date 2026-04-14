use std::env;
use std::path::PathBuf;

fn main() {
    let mut builder = cc::Build::new();

    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/chbsp_dummy.c");
    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/extra/ch_extra_display_utils.c");
    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/ch_driver.c");
    builder.file(
        "/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/sensor_fw/icu_init/icu_init.c",
    );
    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/sensor_fw/icu_init/icu_init_fw.c");

    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/sensor_fw/icu_gpt/icu_gpt_fw.c");
    builder.file(
        "/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/sensor_fw/icu_gpt/icu_gpt.c",
    );
    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/sensor_fw/icu_gpt/_icu_gpt_plugin_version.c");
    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/ch_api.c");
    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/ch_math_utils.c");
    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/ch_log.c");
    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/ch_rangefinder.c");
    builder.file("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/ch_common.c");

    builder
        .define("INCLUDE_SHASTA_SUPPORT", "1")
        .define("CHIRP_SENSOR_INT_PIN", "1")
        .include("/home/will/git/ultrasonic/ultrasonic/soniclib")
        .include("/home/will/git/ultrasonic/ultrasonic/soniclib/invn")
        .include("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/icu_interface")
        .include("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib")
        .include("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/details")
        .include("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/sensor_fw/icu_init")
        .include("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/sensor_fw/icu_gpt");

    builder.compile("soniclib");

    println!(
        "cargo:rerun-if-changed=/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/soniclib.h"
    );

    let bindings = bindgen::Builder::default()
        .header("/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/soniclib.h")
        .clang_arg("-I/home/will/git/ultrasonic/ultrasonic/soniclib")
        .clang_arg("-I/home/will/git/ultrasonic/ultrasonic/soniclib/invn")
        .clang_arg("-I/home/will/git/ultrasonic/ultrasonic/soniclib/invn/icu_interface")
        .clang_arg("-I/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib")
        .clang_arg("-I/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/details")
        .clang_arg("-I/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/sensor_fw/icu_init")
        .clang_arg("-I/home/will/git/ultrasonic/ultrasonic/soniclib/invn/soniclib/sensor_fw/icu_gpt")
        .clang_arg("-DINCLUDE_SHASTA_SUPPORT=1")
        .clang_arg("-DCHIRP_SENSOR_INT_PIN=1")
        .blocklist_item("FP_NAN")
        .blocklist_item("FP_INFINITE")
        .blocklist_item("FP_ZERO")
        .blocklist_item("FP_SUBNORMAL")
        .blocklist_item("FP_NORMAL")
        .use_core()
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}
