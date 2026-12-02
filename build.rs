fn main() {
    build_ingest();
    build_version_resource();
    assert_eq!(
        std::env::var("TARGET").as_deref(),
        Ok("x86_64-pc-windows-msvc"),
        "the Shroudtopia adapter requires the Windows x64 MSVC ABI"
    );
    println!("cargo:rerun-if-changed=src/shroudtopia.cpp");
    cc::Build::new()
        .cpp(true)
        .std("c++17")
        .static_crt(true)
        .define(
            "GUARDIAN_VERSION",
            Some(concat!("\"", env!("CARGO_PKG_VERSION"), "\"")),
        )
        .file("src/shroudtopia.cpp")
        .compile("guardian_shroudtopia");
}

fn build_version_resource() {
    use std::{env, fs, path::PathBuf};

    println!("cargo:rerun-if-changed=src/guardian-version.rc");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let version = env!("CARGO_PKG_VERSION");
    let major: u16 = env!("CARGO_PKG_VERSION_MAJOR")
        .parse()
        .expect("Windows major version");
    let minor: u16 = env!("CARGO_PKG_VERSION_MINOR")
        .parse()
        .expect("Windows minor version");
    let patch: u16 = env!("CARGO_PKG_VERSION_PATCH")
        .parse()
        .expect("Windows patch version");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("build output directory"));
    fs::write(
        output.join("guardian-version.h"),
        format!(
            "#define GUARDIAN_VERSION_NUMBER {major},{minor},{patch},0\n\
             #define GUARDIAN_VERSION_TEXT \"{version}\"\n\
             #define GUARDIAN_FILENAME \"guardian.dll\"\n\
             #define GUARDIAN_DESCRIPTION \"Enshrouded Server Guardian for Shroudtopia and Kiln\"\n"
        ),
    )
    .expect("write Guardian version resource definitions");
    embed_resource::compile_for_cdylib("src/guardian-version.rc", embed_resource::NONE)
        .manifest_required()
        .expect("compile mandatory Windows DLL version resource");
}

fn build_ingest() {
    use std::{env, fs, path::PathBuf};
    println!("cargo:rerun-if-changed=build.rs");
    let version = env::var("CARGO_PKG_VERSION").expect("package version");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("build output directory"));
    let token_path = output.join(format!("cluster-ingest-{version}.txt"));
    if !token_path.is_file() {
        let mut bytes = [0u8; 32];
        #[cfg(windows)]
        {
            use windows_sys::Win32::Security::Cryptography::{
                BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            };
            let status = unsafe {
                BCryptGenRandom(
                    std::ptr::null_mut(),
                    bytes.as_mut_ptr(),
                    bytes.len() as u32,
                    BCRYPT_USE_SYSTEM_PREFERRED_RNG,
                )
            };
            assert_eq!(status, 0, "could not generate the cluster ingest token");
        }
        #[cfg(not(windows))]
        {
            use std::io::Read;
            fs::File::open("/dev/urandom")
                .and_then(|mut random| random.read_exact(&mut bytes))
                .expect("generate the cluster ingest token");
        }
        let token: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
        let temporary = token_path.with_extension("tmp");
        fs::write(&temporary, token).expect("write the build ingest token");
        fs::rename(temporary, token_path).expect("save the build ingest token");
    }
}
