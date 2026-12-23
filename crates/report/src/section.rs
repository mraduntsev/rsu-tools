//! Which of the eight sections a document holds.
//!
//! The list is the contract of `docs/contracts/report.md`, and it lives here
//! once: the writer of the document, the window that shows a check box for each
//! section and the title block all ask this module. A section that the rows
//! cannot fill is not available, and the same answer serves the writer and the
//! window, so the two cannot disagree about a document that has no comparison
//! in it.

use rsu_extremes::Analysis;

/// One of the eight sections of the document, in the order a reader meets them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    /// The workbooks the run read.
    Files,
    /// The governing values and the row they come from.
    Extremes,
    /// The ends of every force inside every load group.
    ByGroup,
    /// The worst criteria of every force.
    ByCriterion,
    /// The element that holds each end, and the margin to the second one.
    Held,
    /// The rows that carry the most at once.
    Loading,
    /// The spread of every column.
    Summary,
    /// The files against the first one, in percentages.
    Comparison,
}

impl Section {
    /// The name of the section: the heading of the document and the line of the
    /// window are the same words, so a reader who saw the check box finds the
    /// section in Word.
    pub fn name(self) -> &'static str {
        match self {
            Section::Files => "Прочитанные файлы",
            Section::Extremes => "Экстремумы и контекст строк",
            Section::ByGroup => "Экстремумы по группам Г",
            Section::ByCriterion => "Экстремумы по критериям КРТ",
            Section::Held => "Кто держит экстремум",
            Section::Loading => "Суммарная нагруженность строк",
            Section::Summary => "Сводка по группе",
            Section::Comparison => "Сравнение по файлам",
        }
    }

    /// What the section holds, in one line, for the window.
    pub fn about(self) -> &'static str {
        match self {
            Section::Files => "имя, лист, строки и элементы каждого файла",
            Section::Extremes => "min и max каждого усилия и строка, где они достигнуты",
            Section::ByGroup => "от чего зависит пик: A1, B1, D1",
            Section::ByCriterion => "худшие сочетания каждого усилия",
            Section::Held => "элемент, который держит пик, и запас до второго",
            Section::Loading => "индекс S: худшая строка, не пик ни одного усилия",
            Section::Summary => "размах, среднее, σ, квартили и хвосты",
            Section::Comparison => "проценты к первому файлу",
        }
    }

    /// Every section, in the order of the document.
    pub const ALL: [Section; 8] = [
        Section::Files,
        Section::Extremes,
        Section::ByGroup,
        Section::ByCriterion,
        Section::Held,
        Section::Loading,
        Section::Summary,
        Section::Comparison,
    ];

    /// Whether the section is written whatever the caller asked for.
    ///
    /// A report that does not say what it read, which value governs and how the
    /// column is spread is not a report, so those three
    /// cannot be turned off; the others answer a narrower question and a reader
    /// may leave them out.
    pub fn always(self) -> bool {
        matches!(self, Section::Files | Section::Extremes | Section::Summary)
    }

    /// The bit of this section in [`Sections`].
    fn bit(self) -> u8 {
        match self {
            Section::Files => 1,
            Section::Extremes => 1 << 1,
            Section::ByGroup => 1 << 2,
            Section::ByCriterion => 1 << 3,
            Section::Held => 1 << 4,
            Section::Loading => 1 << 5,
            Section::Summary => 1 << 6,
            Section::Comparison => 1 << 7,
        }
    }
}

/// The sections a caller asked for.
///
/// A section that [`Section::always`] names is held whatever this set says: the
/// set cannot take a document below the contract.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sections {
    chosen: u8,
}

impl Sections {
    /// Every section.
    pub const fn all() -> Self {
        Self { chosen: u8::MAX }
    }

    /// The set without `section`.
    pub fn without(self, section: Section) -> Self {
        Self {
            chosen: self.chosen & !section.bit(),
        }
    }

    /// The set with `section`.
    pub fn with(self, section: Section) -> Self {
        Self {
            chosen: self.chosen | section.bit(),
        }
    }

    /// Whether the document holds `section`, whatever the rows say.
    pub fn holds(self, section: Section) -> bool {
        section.always() || self.chosen & section.bit() != 0
    }
}

impl Default for Sections {
    fn default() -> Self {
        Self::all()
    }
}

/// Whether the rows can fill `section`.
///
/// The answer is the same for the writer, which leaves an empty section out
/// rather than printing a heading with nothing under it, and for the window,
/// which greys the check box of a section that has nothing to say.
pub fn available(section: Section, books: usize, analysis: &Analysis) -> bool {
    match section {
        Section::Files | Section::Extremes => true,
        Section::ByGroup => !analysis.groups().is_empty() && !analysis.groups_all().is_empty(),
        Section::ByCriterion => !analysis.criteria_all().is_empty(),
        Section::Held => !analysis.held_all().is_empty(),
        Section::Loading => !analysis.loading().rows.is_empty(),
        Section::Summary => !analysis.statistics_all().is_empty(),
        Section::Comparison => books > 1,
    }
}
