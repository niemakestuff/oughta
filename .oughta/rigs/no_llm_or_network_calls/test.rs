use crate::common;
use crate::helpers::architecture::*;
use common::file;

#[test]
fn no_llm_or_network_calls() {
    let found = locked_among(&[
        "reqwest",
        "ureq",
        "hyper",
        "curl",
        "isahc",
        "attohttpc",
        "surf",
        "minreq",
        "tungstenite",
        "h2",
        "rustls",
        "native-tls",
        "async-openai",
        "openai",
        "anthropic",
        "ollama-rs",
    ]);
    assert!(found.is_empty(), "network or LLM client crates: {found:?}");
    let files = sources_containing(&[
        "std::net",
        "TcpStream",
        "UdpSocket",
        "TcpListener",
        "unix::net",
        "UnixStream",
        "UnixListener",
        "UnixDatagram",
        "WinSock",
        "socket(",
    ]);
    assert!(files.is_empty(), "network code in {files:?}");
    // Nor do the system crates' features bring sockets in.
    let manifest = file("Cargo.toml");
    let nix = &toml_section_keys(&manifest, "[target.'cfg(unix)'.dependencies]")["nix"];
    assert!(
        !nix.contains("\"socket\"") && !nix.contains("\"net\""),
        "nix with sockets: {nix}"
    );
    for section in [
        "[target.'cfg(windows)'.dependencies]",
        "[target.'cfg(windows)'.dev-dependencies]",
    ] {
        let windows = &toml_section_keys(&manifest, section)["windows-sys"];
        assert!(
            !windows.contains("Networking"),
            "windows-sys with networking: {windows}"
        );
    }
}
