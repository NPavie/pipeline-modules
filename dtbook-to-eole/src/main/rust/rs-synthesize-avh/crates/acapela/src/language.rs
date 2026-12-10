//! Language code table — port of `toLanguage()` from acapela.cpp.

/// Map an Acapela language identifier (Windows LCID-style, from
/// `NSC_FINDVOICE_DATA.nLanguage`) to its BCP-47 style locale code.
///
/// Port of `toLanguage()`: unknown codes yield `""` (empty string).
pub fn language_code(lang_code: i32) -> &'static str {
    match lang_code {
        1036 => "fr-FR",   // FRENCH
        1046 => "pt-BR",   // BRAZILIAN
        1031 => "de-DE",   // GERMAN
        2057 => "en-GB",   // ENGLISH
        1040 => "it-IT",   // ITALIAN
        1034 => "es-ES",   // SPANISH
        1033 => "en-US",   // AMERICAN
        1049 => "ru-RU",   // RUSSIAN
        1045 => "pl-PL",   // POLISH
        1029 => "cs-CZ",   // CZECH
        1043 => "nl-NL",   // DUTCH
        5121 => "ar-DZ",   // ARABIC (ALGERIA)
        1025 => "ar-SA",   // ARABIC (SAUDI ARABIA)
        1055 => "tr-TR",   // TURKISH
        1030 => "da-DK",   // DANISH
        2070 => "pt-PT",   // PORTUGUESE
        1039 => "is-IS",   // ICELANDIC
        1035 => "fi-FI",   // FINNISH
        1053 => "sv-SE",   // SWEDISH
        1044 => "nb-NO",   // NORWEGIAN
        2067 => "nl-BE",   // BELGIAN DUTCH
        2060 => "fr-BE",   // BELGIAN FRENCH
        1041 => "ja-JP",   // JAPANESE
        1042 => "ko-KR",   // KOREAN
        2052 => "zh-CN",   // MANDARIN CHINESE
        3084 => "fr-CA",   // CANADIAN FRENCH
        1080 => "fo-FO",   // FAROESE
        1032 => "el-GR",   // GREEK
        16393 => "en-IN",  // INDIAN ENGLISH
        2077 => "sv-FI",   // FINLAND SWEDISH
        1027 => "ca-ES",   // CATALAN
        21514 => "es-US",  // US SPANISH
        62493 => "scyr",   // SCANIAN SWEDISH
        58397 => "sv-SE",  // GOTHENBURG SWEDISH
        3081 => "en-AU",   // AUSTRALIAN ENGLISH
        3079 => "de-AT",   // AUSTRIAN GERMAN
        49161 => "en-SA",  // SAUDI ARABIAN ENGLISH
        1537 => "en-GB",   // SCOTTISH ENGLISH
        1083 => "se-NO",   // NORTH SAMI
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_languages() {
        assert_eq!(language_code(1036), "fr-FR");
        assert_eq!(language_code(1033), "en-US");
        assert_eq!(language_code(3084), "fr-CA");
        assert_eq!(language_code(62493), "scyr");
    }

    #[test]
    fn unknown_language_is_empty() {
        assert_eq!(language_code(9999), "");
    }
}
