use super::*;

#[test]
fn canonical_drops_the_verbatim_prefix() {
    let dir = tempfile::tempdir().unwrap();
    let path = canonical(dir.path());
    assert!(path.is_absolute(), "{path:?}");
    assert!(!path.to_string_lossy().starts_with(r"\\?\"), "{path:?}");
    assert_eq!(
        strip_verbatim(PathBuf::from(r"\\?\C:\work\project")),
        PathBuf::from(r"C:\work\project")
    );
    assert_eq!(
        strip_verbatim(PathBuf::from(r"\\?\UNC\server\share\project")),
        PathBuf::from(r"\\server\share\project")
    );
    // A name that isn't valid Unicode stays as it is.
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let wide = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        let odd = |prefix: &str| {
            PathBuf::from(std::ffi::OsString::from_wide(
                &[wide(prefix), vec![u16::from(b'p'), 0xD800]].concat(),
            ))
        };
        assert_eq!(strip_verbatim(odd(r"\\?\C:\")), odd(r"C:\"));
        assert_eq!(strip_verbatim(odd(r"\\?\UNC\s\h\")), odd(r"\\s\h\"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let odd = std::ffi::OsStr::from_bytes(b"/p\xff");
        assert_eq!(strip_verbatim(PathBuf::from(odd)), PathBuf::from(odd));
    }
}
