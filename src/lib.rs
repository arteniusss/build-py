#![doc = include_str!("../README.md")]

use std::{
    env::var,
    error::Error,
    fs::{File, create_dir_all},
    path::{PathBuf, absolute},
    process::{Command, Stdio},
};

macro_rules! path_from_env {
    ($env_var:expr, $default:expr) => {
        if let Some(value) = option_env!($env_var) {
            PathBuf::from(value)
        } else {
            PathBuf::from($default)
        }
    };
}

macro_rules! stream_from_env {
    ($env_var:expr) => {
        if let Some(value) = option_env!($env_var) {
            Stdio::from(File::create(value)?)
        } else {
            Stdio::inherit()
        }
    };
}

pub fn build() -> Result<(), Box<dyn Error>> {
    // 1. configure

    let mut python = Command::new(path_from_env!("BUILDPY_PYTHON", "python3"));
    let mut rustfmt = Command::new("rustfmt");

    let script = {
        let root_dir = PathBuf::from(var("CARGO_MANIFEST_DIR")?);
        let path = root_dir.join(path_from_env!("BUILDPY_SCRIPT", "scripts/build.py"));
        absolute(path)?
    };

    let output = {
        let out_dir = PathBuf::from(var("OUT_DIR")?);
        let path = out_dir.join(path_from_env!("BUILDPY_OUTPUT", "generated.rs"));
        absolute(path)?
    };

    let color = if cfg!(feature = "color") && option_env!("BUILDPY_STDERR").is_none() {
        "1"
    } else {
        ""
    };

    // 2. generate

    if let Some(parent) = output.parent() {
        create_dir_all(parent)?;
    }

    File::create(&output)?;

    if cfg!(feature = "auto-gen") {
        python.arg("-c").arg(include_str!("../res/main.py"));
    } else {
        python.arg(&script);
    }

    if !python
        .env("BUILDPY_SCRIPT", &script)
        .env("BUILDPY_OUTPUT", &output)
        .env("FORCE_COLOR", &color)
        .stdout(stream_from_env!("BUILDPY_STDOUT"))
        .stderr(stream_from_env!("BUILDPY_STDERR"))
        .status()?
        .success()
    {
        return Err("python error".into());
    }

    // 3. format [optional]

    #[cfg(feature = "format")]
    {
        if !rustfmt
            .arg(&output)
            .stdout(stream_from_env!("BUILDPY_STDOUT"))
            .stderr(stream_from_env!("BUILDPY_STDERR"))
            .status()?
            .success()
        {
            return Err("rustfmt error".into());
        }
    }

    Ok(())
}
