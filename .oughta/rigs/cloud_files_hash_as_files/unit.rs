#[cfg(windows)]
use super::*;

// Cloud files exist only on Windows.
#[cfg(windows)]
#[test]
fn cloud_files_hash_as_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let rigs = root.join(".oughta").join("rigs");
    std::fs::create_dir_all(rigs.join("a")).unwrap();
    std::fs::write(rigs.join("a").join("rig.star"), "X = 1\n").unwrap();
    let ignores = Ignores::new(root);
    let before = list_files(&rigs.join("a"), &root.join(".oughta"), &ignores).unwrap();
    let before_boundary = boundary(root, &ignores);
    // A file OneDrive or another sync app keeps is a reparse point, but not a link.
    let Some(_cloud) =
        cloud::Root::new(&rigs, &[&rigs.join("a"), &rigs.join("a").join("rig.star")])
    else {
        eprintln!("cloud files unavailable here; skipped");
        return;
    };
    let after = list_files(&rigs.join("a"), &root.join(".oughta"), &ignores).unwrap();
    let rels = |f: &[HashedFile]| f.iter().map(|f| f.rel.clone()).collect::<Vec<_>>();
    assert_eq!(rels(&after), rels(&before));
    assert_eq!(boundary(root, &ignores), before_boundary);
}

/// Turns files into cloud files, as a sync app does, and shows them as such to this process.
#[cfg(windows)]
mod cloud {
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    use std::os::windows::io::AsRawHandle;
    use std::path::{Path, PathBuf};

    use windows_sys::Win32::Storage::CloudFilters::*;

    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn RtlSetProcessPlaceholderCompatibilityMode(mode: i8) -> i8;
    }

    fn wide(p: &Path) -> Vec<u16> {
        p.as_os_str().encode_wide().chain([0]).collect()
    }

    pub struct Root(PathBuf);

    impl Root {
        /// Registers `root` as a sync root and makes each of `paths` a cloud file in sync.
        pub fn new(root: &Path, paths: &[&Path]) -> Option<Root> {
            let name = wide(Path::new("oughta tests"));
            let version = wide(Path::new("1"));
            let id = b"oughta";
            let registration = CF_SYNC_REGISTRATION {
                StructSize: size_of::<CF_SYNC_REGISTRATION>() as u32,
                ProviderName: name.as_ptr(),
                ProviderVersion: version.as_ptr(),
                SyncRootIdentity: id.as_ptr().cast(),
                SyncRootIdentityLength: id.len() as u32,
                ProviderId: windows_sys::core::GUID::from_u128(
                    0x6f75_6768_7461_0000_0000_0000_0000_0001,
                ),
                ..Default::default()
            };
            let mut policies: CF_SYNC_POLICIES = unsafe { std::mem::zeroed() };
            policies.StructSize = size_of::<CF_SYNC_POLICIES>() as u32;
            policies.Hydration.Primary = CF_HYDRATION_POLICY_FULL;
            policies.Population.Primary = CF_POPULATION_POLICY_ALWAYS_FULL;
            let registered = unsafe {
                CfRegisterSyncRoot(
                    wide(root).as_ptr(),
                    &registration,
                    &policies,
                    CF_REGISTER_FLAG_NONE,
                )
            };
            if registered != 0 {
                return None;
            }
            let guard = Root(root.to_path_buf());
            for path in paths {
                const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
                let file = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .custom_flags(FILE_FLAG_BACKUP_SEMANTICS)
                    .open(path)
                    .ok()?;
                let converted = unsafe {
                    CfConvertToPlaceholder(
                        file.as_raw_handle() as _,
                        b"x".as_ptr().cast(),
                        1,
                        CF_CONVERT_FLAG_MARK_IN_SYNC,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    )
                };
                if converted != 0 {
                    return None;
                }
            }
            // Most programs see cloud files as reparse points; make sure this one does.
            unsafe { RtlSetProcessPlaceholderCompatibilityMode(2) };
            const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
            for path in paths {
                let meta = std::fs::symlink_metadata(path).unwrap();
                assert_ne!(meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT, 0);
            }
            Some(guard)
        }
    }

    impl Drop for Root {
        fn drop(&mut self) {
            unsafe { CfUnregisterSyncRoot(wide(&self.0).as_ptr()) };
        }
    }
}
