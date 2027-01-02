#![forbid(unsafe_code)]

//! fwupd CLI — firmware update interface for SigmaOS.

use sigmaos_fwupd::{self as so, CliOptions, FirmwareDevice, Fwupd};
use std::path::PathBuf;
use std::process::ExitCode;

const PROG: &str = "fwupd";

fn usage() -> &'static str {
    "Usage: fwupd [<option>…] <command>\n\
     \n\
     Commands:\n\
     \x20 --get-devices           list all firmware devices\n\
     \x20 --get-updates           check for available firmware updates\n\
     \x20 --install <dev> <file>  install firmware <file> on device <dev>\n\
     \x20 --verify <file>         verify firmware signature without flashing\n\
     \x20 --rollback <dev>        rollback device <dev> to previous firmware\n\
     \n\
     Options:\n\
     \x20 --no-signature          skip signature verification (insecure)\n\
     \x20 --quiet                 quiet operation, minimal output\n\
     \x20 --verbose               verbose output\n\
     \x20 --help                  show this help message\n\
     \x20 --version               show the version\n"
}

fn usage_error(msg: &str) -> i32 {
    eprintln!("{PROG}: error: {msg}");
    eprintln!();
    eprintln!("Use --help for help about firmware updates.");
    2
}

fn parse_args() -> Result<CliOptions, i32> {
    let mut opts = CliOptions::default();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "--help" | "-h" => {
                print!("{}", usage());
                return Err(0);
            }
            "--version" => {
                println!("fwupd (SigmaOS) 0.1.0");
                return Err(0);
            }
            "--get-devices" => opts.get_devices = true,
            "--get-updates" => opts.get_updates = true,
            "--verify" => {
                i += 1;
                let p = args
                    .get(i)
                    .cloned()
                    .ok_or_else(|| usage_error("--verify takes a file path"))?;
                opts.verify_only = Some(PathBuf::from(p));
            }
            "--rollback" => {
                i += 1;
                let d = args
                    .get(i)
                    .cloned()
                    .ok_or_else(|| usage_error("--rollback takes a device id"))?;
                opts.rollback_device = Some(d);
            }
            "--install" => {
                i += 1;
                let d = args
                    .get(i)
                    .cloned()
                    .ok_or_else(|| usage_error("--install takes a device id"))?;
                opts.install_device = Some(d);
                i += 1;
                let f = args
                    .get(i)
                    .cloned()
                    .ok_or_else(|| usage_error("--install takes a firmware file"))?;
                opts.install_firmware = Some(PathBuf::from(f));
            }
            "--no-signature" => opts.require_signature = false,
            "--quiet" | "-q" => opts.quiet = true,
            "--verbose" | "-v" => opts.verbose = true,
            s if s.starts_with('-') => return Err(usage_error(&format!("unknown option {s}"))),
            _ => return Err(usage_error("unexpected positional argument")),
        }
        i += 1;
    }
    Ok(opts)
}

fn main() -> ExitCode {
    let opts = match parse_args() {
        Ok(o) => o,
        Err(code) => return ExitCode::from(code as u8),
    };

    // Build device manager with default in-memory backend.
    let mut manager = so::DeviceManager::new(PathBuf::from("/var/log/sigmaos/fwupd.log"));
    manager.register_backend(Box::new(so::MemoryFlashBackend));
    manager.add_device(FirmwareDevice {
        device_id: "uefi/system".to_string(),
        vendor: "SigmaOS".to_string(),
        device: "system firmware".to_string(),
        version: "1.0.0".to_string(),
        component: "uefi".to_string(),
        version_min: None,
        version_max: None,
        flags: so::DeviceFlags {
            updatable: true,
            removable: false,
            double_buffer: true,
            requires_reboot: true,
        },
    });

    let mut fwupd = Fwupd::new(manager)
        .with_require_signature(opts.require_signature)
        .with_quiet(opts.quiet);

    if opts.get_devices {
        for d in fwupd.list_devices() {
            println!(
                "{} {} {} {} {}",
                d.device_id, d.vendor, d.device, d.version, d.component
            );
        }
        return ExitCode::SUCCESS;
    }

    if let Some(fw_path) = opts.verify_only {
        match fwupd.verify_only(&fw_path) {
            Ok(meta) => {
                if !opts.quiet {
                    println!(
                        "verified: {} {} {} {} size={} format={:?}",
                        meta.vendor,
                        meta.device,
                        meta.version,
                        meta.component,
                        meta.size,
                        meta.file_format
                    );
                }
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("{PROG}: error: {e}");
                return ExitCode::from(2);
            }
        }
    }

    if let Some(device_id) = opts.rollback_device {
        match fwupd.rollback_device(&device_id) {
            Ok(()) => return ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{PROG}: error: {e}");
                return ExitCode::from(2);
            }
        }
    }

    if let Some(device_id) = &opts.install_device {
        if let Some(fw_path) = &opts.install_firmware {
            match fwupd.install(device_id, fw_path) {
                Ok(result) => {
                    println!(
                        "installed on {}: {} → {} success={} rolled_back={}",
                        result.device_id,
                        result.old_version,
                        result.new_version,
                        result.success,
                        result.rolled_back
                    );
                    return ExitCode::SUCCESS;
                }
                Err(e) => {
                    eprintln!("{PROG}: error: {e}");
                    return ExitCode::from(2);
                }
            }
        } else {
            eprintln!("{PROG}: error: --install requires a firmware file");
            return ExitCode::from(2);
        }
    }

    eprintln!("{PROG}: error: no command specified");
    eprintln!();
    eprintln!("{}", usage());
    ExitCode::from(2)
}
