use std::fs;
use std::path::Path;

use sigmaos_fwupd::{
    DeviceFlags, DeviceManager, FirmwareDevice, FirmwareFormat, FirmwareMetadata, FwError, Fwupd,
    MemoryFlashBackend,
};

fn sample_device(updatable: bool) -> FirmwareDevice {
    FirmwareDevice {
        device_id: "nvme0-sigmaos".into(),
        vendor: "SigmaStorage".into(),
        device: "NVMe-SSD".into(),
        version: "1.0.0".into(),
        component: "controller".into(),
        version_min: None,
        version_max: None,
        flags: DeviceFlags {
            updatable,
            removable: false,
            double_buffer: true,
            requires_reboot: false,
        },
    }
}

#[test]
fn install_cab_firmware_succeeds_and_records_history() {
    // Arrange
    let tmp = std::env::temp_dir().join("sigmaos_fwupd_test");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).expect("create temp dir");
    let log_path = tmp.join("fwupd.log");
    let cab_path = tmp.join("firmware.cab");
    // Minimal MSCF header (>= 36 bytes) so detect_format + parse_cab succeed.
    let mut cab = vec![0u8; 64];
    cab[0..4].copy_from_slice(b"MSCF");
    fs::write(&cab_path, &cab).expect("write cab fixture");

    let mut mgr = DeviceManager::new(log_path);
    mgr.register_backend(Box::new(MemoryFlashBackend));
    mgr.add_device(sample_device(true));
    let mut fwupd = Fwupd::new(mgr).with_quiet(true);

    // Act
    let res = fwupd
        .install("nvme0-sigmaos", &cab_path)
        .expect("cab install succeeds");
    let history = fwupd.history().to_vec();
    let _ = fs::remove_dir_all(&tmp);

    // Assert
    assert!(res.success);
    assert!(!res.rolled_back);
    assert_eq!(history.len(), 1);
    assert_eq!(history[0].action, "install");
}

#[test]
fn install_rejects_missing_or_non_updatable_device() {
    // Arrange
    let tmp = std::env::temp_dir().join("sigmaos_fwupd_err_test");
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).expect("create temp dir");
    let mut mgr = DeviceManager::new(tmp.join("fwupd.log"));
    mgr.add_device(sample_device(false));
    let mut fwupd = Fwupd::new(mgr).with_quiet(true);

    // Act
    let missing = fwupd
        .install("unknown-dev", Path::new("missing.cab"))
        .expect_err("missing device must fail");
    let locked = fwupd
        .install("nvme0-sigmaos", Path::new("missing.cab"))
        .expect_err("non-updatable device must fail");
    let _ = fs::remove_dir_all(&tmp);

    // Assert
    assert!(matches!(missing, FwError::DeviceNotFound(_)));
    assert!(matches!(locked, FwError::FlashFailed(_)));
}

#[test]
fn verify_firmware_rejects_empty_checksum_when_signature_required() {
    // Arrange
    let mgr = DeviceManager::new(std::env::temp_dir().join("sigmaos_fwupd_sig.log"));
    let fwupd = Fwupd::new(mgr)
        .with_require_signature(true)
        .with_quiet(true);
    let unsigned = FirmwareMetadata {
        vendor: "Sigma".into(),
        device: "NIC".into(),
        version: "2.0.0".into(),
        component: "pxe".into(),
        size: 1024,
        checksum: String::new(),
        file_path: "nic.bin".into(),
        file_format: FirmwareFormat::Bin,
    };

    // Act
    let err = fwupd
        .verify_firmware(&unsigned)
        .expect_err("unsigned firmware must fail");

    // Assert
    assert!(matches!(err, FwError::SignatureInvalid(_)));
}
