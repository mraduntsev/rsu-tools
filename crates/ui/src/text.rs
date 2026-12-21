//! Interface text. The keys are English; the catalogue is Russian.

/// Returns the text for `key`, or the key itself when the catalogue is missing it.
pub fn t(key: &'static str) -> &'static str {
    match key {
        "app.title" => "rsu-tools",
        "app.subtitle" => "отчёт по РСУ и разбивка по маркам",
        "tab.report" => "Отчёт",
        "tab.split" => "Разбивка",
        "report.title" => "Отчёт по экстремумам РСУ",
        "report.hint" => "Выберите папку с выгрузками — таблица появится здесь.",
        "split.title" => "Разбивка по маркам",
        "split.hint" => "Выберите папку с выгрузками — стойки и раскосы появятся здесь.",
        "action.export" => "Выгрузить",
        "action.export_blocked" => "Пока нет данных: сначала выберите папку.",
        "theme.light" => "Светлая тема",
        "theme.dark" => "Тёмная тема",
        _ => key,
    }
}

#[cfg(test)]
mod tests {
    use super::t;

    const KEYS: &[&str] = &[
        "app.title",
        "app.subtitle",
        "tab.report",
        "tab.split",
        "report.title",
        "report.hint",
        "split.title",
        "split.hint",
        "action.export",
        "action.export_blocked",
        "theme.light",
        "theme.dark",
    ];

    #[test]
    fn every_key_has_its_own_text() {
        for key in KEYS {
            let text = t(key);
            assert_ne!(text, *key, "key {key} has no text");
            assert!(!text.is_empty(), "key {key} is empty");
        }
    }

    #[test]
    fn the_catalogue_is_russian() {
        let text = t("tab.report");
        assert!(text.chars().any(|c| ('А'..='я').contains(&c)), "{text}");
    }
}
