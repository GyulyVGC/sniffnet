#![allow(clippy::match_same_arms)]

use crate::translations::types::language::Language;

pub fn waiting_stdin_translation(language: Language) -> &'static str {
    match language {
        Language::EN => {
            "Waiting for PCAP data from stdin...\n\n\
             Make sure the input stream is providing valid PCAP data."
        }
        Language::IT => {
            "In attesa di dati PCAP da stdin...\n\n\
             Assicurati che il flusso di input fornisca dati PCAP validi."
        }
        _ => {
            "Waiting for PCAP data from stdin...\n\n\
             Make sure the input stream is providing valid PCAP data."
        }
    }
}
