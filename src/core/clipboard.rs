use crate::core::error::ZapError;
use std::borrow::Cow;
use std::env;
use std::io::{self, Write};
use std::process::{Command, Stdio};

/// Program yang menyalin isi stdin-nya ke clipboard.
#[derive(Debug)]
struct Tool {
    program: &'static str,
    args: &'static [&'static str],
    // Nama paketnya, untuk pesan saat program ini belum terpasang.
    install: &'static str,
}

const PBCOPY: Tool = Tool {
    program: "pbcopy",
    args: &[],
    install: "pbcopy",
};
const CLIP: Tool = Tool {
    program: "clip",
    args: &[],
    install: "clip",
};
const WL_COPY: Tool = Tool {
    program: "wl-copy",
    // Tanpa jenis ini, wl-copy menebaknya dari isi, dan HTML bisa tertempel sebagai teks kaya.
    args: &["--type", "text/plain"],
    install: "wl-clipboard",
};
const XCLIP: Tool = Tool {
    program: "xclip",
    args: &["-selection", "clipboard"],
    install: "xclip atau xsel",
};
const XSEL: Tool = Tool {
    program: "xsel",
    args: &["--clipboard", "--input"],
    install: "xclip atau xsel",
};

/// Salin teks ke clipboard lewat alat bawaan sistem.
/// Menunggu alatnya selesai, jadi jangan dipanggil dari thread yang menggambar layar.
pub fn copy(text: &str) -> Result<(), ZapError> {
    copy_with(&available_tools(), text)
}

// Urut dari yang paling cocok. Sesi Wayland biasanya punya X11 juga, sebagai cadangan.
fn available_tools() -> Vec<Tool> {
    if cfg!(target_os = "macos") {
        vec![PBCOPY]
    } else if cfg!(windows) {
        vec![CLIP]
    } else {
        display_tools(has_value("WAYLAND_DISPLAY"), has_value("DISPLAY"))
    }
}

fn has_value(variable: &str) -> bool {
    env::var_os(variable).is_some_and(|value| !value.is_empty())
}

fn display_tools(wayland: bool, x11: bool) -> Vec<Tool> {
    let mut tools = Vec::new();
    if wayland {
        tools.push(WL_COPY);
    }
    if x11 {
        tools.extend([XCLIP, XSEL]);
    }
    tools
}

// Pakai alat pertama yang berhasil. Kegagalan alat yang terpasang lebih berguna
// untuk dilaporkan daripada alat lain yang tidak ada.
fn copy_with(tools: &[Tool], text: &str) -> Result<(), ZapError> {
    let mut failure = None;
    for tool in tools {
        match run(tool, text) {
            Ok(()) => return Ok(()),
            Err(source) if source.kind() == io::ErrorKind::NotFound => {}
            Err(source) => {
                failure.get_or_insert(ZapError::Clipboard {
                    tool: tool.program,
                    source,
                });
            }
        }
    }
    Err(match (failure, tools.first()) {
        (Some(failure), _) => failure,
        (None, Some(tool)) => ZapError::ClipboardToolMissing(tool.install),
        (None, None) => ZapError::ClipboardUnavailable,
    })
}

fn run(tool: &Tool, text: &str) -> io::Result<()> {
    // Output dibuang, bukan ditangkap: wl-copy dan xclip meninggalkan proses latar
    // yang memegang output itu, jadi menunggunya tidak akan pernah selesai.
    let mut child = Command::new(tool.program)
        .args(tool.args)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;

    // Pipa harus ditutup sebelum menunggu, supaya alatnya tahu teksnya sudah habis.
    let written = match child.stdin.take() {
        Some(mut stdin) => stdin.write_all(&encode(text, cfg!(windows))),
        None => Ok(()),
    };
    let status = child.wait()?;
    if !status.success() {
        return Err(io::Error::other(status.to_string()));
    }
    written
}

// `clip` di Windows membaca byte biasa dengan code page lama, bukan UTF-8.
fn encode(text: &str, for_windows: bool) -> Cow<'_, [u8]> {
    if for_windows && !text.is_ascii() {
        Cow::Owned(text.encode_utf16().flat_map(u16::to_le_bytes).collect())
    } else {
        Cow::Borrowed(text.as_bytes())
    }
}

// `copy` sendiri tidak dites, karena akan menimpa clipboard asli milik user.
#[cfg(test)]
mod tests {
    use super::*;

    const MISSING: Tool = Tool {
        program: "zap-alat-yang-tidak-ada",
        args: &[],
        install: "alat-contoh",
    };

    fn programs(tools: &[Tool]) -> Vec<&str> {
        tools.iter().map(|tool| tool.program).collect()
    }

    #[test]
    fn tools_follow_the_display_server() {
        assert_eq!(programs(&display_tools(true, false)), ["wl-copy"]);
        assert_eq!(programs(&display_tools(false, true)), ["xclip", "xsel"]);
        assert_eq!(
            programs(&display_tools(true, true)),
            ["wl-copy", "xclip", "xsel"]
        );
    }

    #[test]
    fn missing_tool_is_named_in_the_error() {
        let error = copy_with(&[MISSING], "isi").unwrap_err();

        assert_eq!(error.to_string(), "Pasang alat-contoh dulu untuk menyalin");
    }

    #[test]
    fn no_display_is_its_own_error() {
        let result = copy_with(&display_tools(false, false), "isi");

        assert!(matches!(result, Err(ZapError::ClipboardUnavailable)));
    }

    #[test]
    fn windows_gets_utf16_only_when_needed() {
        assert_eq!(*encode("abc", true), *b"abc");
        assert_eq!(*encode("é", true), [0xE9, 0x00]);
        assert_eq!(*encode("é", false), *"é".as_bytes());
    }

    #[cfg(unix)]
    mod with_shell {
        use super::*;

        const FAILING: Tool = Tool {
            program: "sh",
            args: &["-c", "cat > /dev/null; exit 3"],
            install: "sh",
        };

        #[test]
        fn next_tool_is_used_and_gets_the_whole_text() {
            // Lebih besar dari isi pipa, dan hanya berhasil kalau semuanya sampai.
            const COUNTING: Tool = Tool {
                program: "sh",
                args: &["-c", "test $(wc -c) -eq 300000"],
                install: "sh",
            };

            copy_with(&[MISSING, FAILING, COUNTING], &"abc".repeat(100_000)).unwrap();
        }

        #[test]
        fn failing_tool_is_reported_over_a_missing_one() {
            let result = copy_with(&[MISSING, FAILING], "isi");

            assert!(matches!(
                result,
                Err(ZapError::Clipboard { tool: "sh", .. })
            ));
        }
    }
}
