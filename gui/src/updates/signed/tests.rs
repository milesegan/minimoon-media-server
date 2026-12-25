//! Run the GitHub backend on loopback. Only a temporary child copy replaces itself.
use super::*;
use std::{
    fs,
    io::{BufRead, BufReader, Cursor, Write},
    net::TcpListener,
    process::Command,
};
use zipsign_api::{sign::copy_and_sign_tar, SigningKey};

#[test]
fn refuses_replays_and_prereleases() {
    assert!(builder(&Version::parse(env!("CARGO_PKG_VERSION")).unwrap(), [0; 32]).is_err());
    assert!(builder(&Version::parse("99.0.0-beta.1").unwrap(), [0; 32]).is_err());
}

#[test]
fn only_a_signed_archive_for_this_release_can_replace_the_install() -> Result<()> {
    let version = Version::new(99, 1, 2);
    let archive = asset(&version);
    let key = SigningKey::from_bytes(&[7; 32]);
    let tmp = tempfile::tempdir()?;
    let binary = format!("{}{}", env!("CARGO_BIN_NAME"), std::env::consts::EXE_SUFFIX);
    let relative = if cfg!(target_os = "macos") {
        format!("MiniMoon Media Server.app/Contents/MacOS/{binary}")
    } else {
        binary
    };
    let installed = tmp.path().join(&relative);
    fs::create_dir_all(installed.parent().unwrap())?;
    fs::copy(std::env::current_exe()?, &installed)?;
    let source = tmp.path().join("source");
    fs::create_dir_all(source.join(&relative).parent().unwrap())?;
    fs::write(
        source.join("main.rs"),
        r#"fn main() { println!("MiniMoon update relaunched"); }"#,
    )?;
    assert!(Command::new("rustc")
        .arg(source.join("main.rs"))
        .arg("-o")
        .arg(source.join(&relative))
        .status()?
        .success());
    let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        Default::default(),
    ));
    #[cfg(not(target_os = "macos"))]
    tar.append_path_with_name(source.join(&relative), &relative)?;
    #[cfg(target_os = "macos")]
    {
        for root in [tmp.path(), source.as_path()] {
            let app = root.join("MiniMoon Media Server.app");
            fs::write(
                app.join("Contents/Info.plist"),
                include_bytes!("../../../Info.plist"),
            )?;
            assert!(Command::new("/usr/bin/codesign")
                .args(["--force", "--sign", "-"])
                .arg(&app)
                .status()?
                .success());
        }
        tar.append_dir_all(
            "MiniMoon Media Server.app",
            source.join("MiniMoon Media Server.app"),
        )?;
    }
    let bytes = tar.into_inner()?.finish()?;

    for context in ["wrong-version.tar.gz", archive.as_str()] {
        let mut signed = Cursor::new(Vec::new());
        copy_and_sign_tar(
            &mut Cursor::new(&bytes),
            &mut signed,
            std::slice::from_ref(&key),
            Some(context.as_bytes()),
        )?;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let base = format!("http://{}", listener.local_addr()?);
        let json = format!(
            r#"{{"tag_name":"v{version}","created_at":"2026-01-01","assets":[{{"name":"{archive}","url":"{base}/asset"}}]}}"#
        );
        let mut update = builder(&version, key.verifying_key().to_bytes())?;
        update.api_base_url(&base).timeout(Duration::from_secs(10));
        #[cfg(target_os = "macos")]
        update.bundle_install_path(tmp.path().join("MiniMoon Media Server.app"));
        #[cfg(not(target_os = "macos"))]
        update.bin_install_path(&installed);
        std::thread::spawn(move || {
            for body in [json.into_bytes(), signed.into_inner()] {
                let (mut stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(&stream);
                let mut line = String::new();
                while reader.read_line(&mut line).unwrap() > 0 && line != "\r\n" {
                    line.clear();
                }
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                )
                .unwrap();
                stream.write_all(&body).unwrap();
            }
        });
        if context == archive {
            // The child uses the production default path discovery and restarts from
            // the original executable path after replacing its own running image.
            let result = Command::new(&installed)
                .args([
                    "--exact",
                    "updates::signed::tests::replace_child",
                    "--ignored",
                    "--nocapture",
                ])
                .env("MINIMOON_TEST_API", &base)
                .current_dir(tmp.path())
                .output()?;
            assert!(
                result.status.success()
                    && String::from_utf8_lossy(&result.stdout)
                        .contains("MiniMoon update relaunched"),
                "{result:?}"
            );
            assert_eq!(fs::read(&installed)?, fs::read(source.join(&relative))?);
        } else {
            let before = fs::metadata(&installed)?.len();
            assert!(update.build()?.update().is_err());
            assert_eq!(fs::metadata(&installed)?.len(), before);
        }
    }
    Ok(())
}

#[test]
#[ignore = "launched only from a disposable copy by the signed update test"]
fn replace_child() -> Result<()> {
    let Ok(base) = std::env::var("MINIMOON_TEST_API") else {
        return Ok(());
    };
    let root = std::env::current_dir()?.canonicalize()?;
    ensure!(
        root.starts_with(std::env::temp_dir().canonicalize()?)
            && root.join("source/main.rs").is_file()
    );
    let exe = std::env::current_exe()?.canonicalize()?;
    ensure!(exe.starts_with(root) && exe.file_stem() == Some(env!("CARGO_BIN_NAME").as_ref()));
    ensure!(base.starts_with("http://127.0.0.1:"));
    let key = SigningKey::from_bytes(&[7; 32]);
    let mut update = builder(&Version::new(99, 1, 2), key.verifying_key().to_bytes())?;
    update.api_base_url(base).timeout(Duration::from_secs(10));
    ensure!(update.build()?.update()?.is_updated());
    match self_update::restart::restart()? {}
}
