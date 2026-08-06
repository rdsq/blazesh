use crate::colors::escseq::EscSeqFormat;
use std::borrow::Cow;

fn format_special(exit_code: &str) -> Option<&'static str> {
    return match exit_code {
        "126" => Some("e403"),
        "127" => Some("e404"),
        "130" => Some("SIGINT"),
        "137" => Some("SIGKILL"),
        "143" => Some("SIGTERM"),
        _ => None,
    };
}

enum CodeConfig {
    Code,
    Message,
    Both,
}

const VAR_NAME: &str = "BLAZESH_EXIT_CODE_FORMAT";

fn get_config() -> CodeConfig {
    let val = std::env::var(VAR_NAME);
    if let Ok(mode) = val {
        return match &mode as &str {
            "code" => CodeConfig::Code,
            "message" => CodeConfig::Message,
            "both" => CodeConfig::Both,
            _ => {
                eprintln!("blazesh: unknown {} value", VAR_NAME);
                CodeConfig::Both
            }
        }
    }
    CodeConfig::Both // default
}

pub fn format_code(escformat: EscSeqFormat, exit_code: &str) -> String {
    let message = match get_config() {
        CodeConfig::Code => Cow::Borrowed(exit_code),
        CodeConfig::Message => Cow::Borrowed(format_special(exit_code).unwrap_or(exit_code)),
        CodeConfig::Both => {
            if exit_code.parse::<u8>().is_err() {
                Cow::Owned(format!("{}/fancy", exit_code))
            } else if let Some(special) = format_special(exit_code) {
                Cow::Owned(format!("{}/{}", exit_code, special))
            } else {
                Cow::Borrowed(exit_code)
            }
        },
    };
    format!(
        "{} ",
        escformat.color("31", &format!("[{}]", message)),
    )
}
