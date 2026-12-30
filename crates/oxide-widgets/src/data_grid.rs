//! Reusable sortable, theme-aware data grid widget built on Iced 0.14 primitives.

use std::cmp::Ordering;

use iced::widget::{Column, Row, button, container, row, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Theme};
use oxide_types::theme::ThemeTokens;

use crate::theme_ext;

/// Sort direction for a [`DataGrid`] column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDir {
    Asc,
    Desc,
}

impl SortDir {
    pub fn toggle(self) -> Self {
        match self {
            Self::Asc => Self::Desc,
            Self::Desc => Self::Asc,
        }
    }

    pub fn indicator(self) -> &'static str {
        match self {
            Self::Asc => "^",
            Self::Desc => "v",
        }
    }
}

/// Active sort state for a [`DataGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortState {
    pub column: usize,
    pub dir: SortDir,
}

impl SortState {
    pub const fn new(column: usize, dir: SortDir) -> Self {
        Self { column, dir }
    }

    /// Click a column header: toggle direction if already active, otherwise sort ascending.
    pub fn toggled(self, column: usize) -> Self {
        if self.column == column {
            Self {
                column,
                dir: self.dir.toggle(),
            }
        } else {
            Self {
                column,
                dir: SortDir::Asc,
            }
        }
    }
}

/// Definition of a single column in a [`DataGrid`].
#[derive(Debug, Clone)]
pub struct ColumnDef {
    pub title: &'static str,
    pub width: Length,
    pub align: Alignment,
}

impl ColumnDef {
    pub const fn new(title: &'static str, width: Length) -> Self {
        Self {
            title,
            width,
            align: Alignment::Start,
        }
    }

    pub const fn with_align(mut self, align: Alignment) -> Self {
        self.align = align;
        self
    }
}

/// A single rendered cell inside a [`DataGrid`] row.
#[derive(Debug, Clone)]
pub struct GridCell {
    pub text: String,
    pub color: Option<Color>,
}

impl GridCell {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            color: None,
        }
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }
}

/// Return row indices sorted by `cmp(a, b, sort.column)` respecting `sort.dir`.
pub fn sort_indices<T>(
    items: &[T],
    sort: SortState,
    cmp: impl Fn(&T, &T, usize) -> Ordering,
) -> Vec<usize> {
    let mut indices: Vec<usize> = (0..items.len()).collect();
    indices.sort_by(|&a, &b| {
        let ord = cmp(&items[a], &items[b], sort.column);
        match sort.dir {
            SortDir::Asc => ord,
            SortDir::Desc => ord.reverse(),
        }
    });
    indices
}

/// Render a compact, theme-aware, sortable data grid.
pub fn data_grid<'a, M: Clone + 'a>(
    columns: &[ColumnDef],
    rows: Vec<Vec<GridCell>>,
    sort: Option<SortState>,
    on_sort: Option<impl Fn(usize) -> M + 'a>,
    tokens: &'a ThemeTokens,
    compact: bool,
) -> Element<'a, M> {
    let header_bg = theme_ext::hover_color(tokens);
    let border_c = theme_ext::border_color(tokens);
    let text_c = theme_ext::text_primary(tokens);
    let muted_c = theme_ext::text_secondary(tokens);
    let accent_c = theme_ext::accent_color(tokens);
    let row_pad_v = if compact { 2 } else { 4 };
    let font_size = if compact { 9.0 } else { 10.0 };

    // Header row
    let mut header = Row::new().spacing(4).align_y(Alignment::Center);
    for (col_idx, col) in columns.iter().enumerate() {
        let is_sorted = sort.map(|s| s.column == col_idx).unwrap_or(false);
        let label = match (is_sorted, sort) {
            (true, Some(s)) => format!("{} {}", col.title, s.dir.indicator()),
            _ => col.title.to_string(),
        };
        let label_color = if is_sorted { accent_c } else { text_c };
        let cell_text = text(label).size(font_size).color(label_color);
        let header_cell: Element<'a, M> = if let Some(ref handler) = on_sort {
            button(cell_text)
                .padding([row_pad_v, 4])
                .width(col.width)
                .style(button::text)
                .on_press(handler(col_idx))
                .into()
        } else {
            container(cell_text)
                .padding([row_pad_v, 4])
                .width(col.width)
                .into()
        };
        header = header.push(header_cell);
    }

    let mut grid = Column::new().spacing(0).width(Length::Fill);
    grid = grid.push(
        container(header)
            .width(Length::Fill)
            .style(move |_: &Theme| container::Style {
                background: Some(Background::Color(header_bg)),
                border: Border {
                    width: 1.0,
                    color: border_c,
                    radius: 0.0.into(),
                },
                ..container::Style::default()
            }),
    );

    // Data rows with subtle zebra striping
    let alt_bg = Color {
        a: 0.03,
        ..text_c
    };
    for (row_idx, cells) in rows.into_iter().enumerate() {
        let mut r = Row::new().spacing(4).align_y(Alignment::Center);
        for (col_idx, cell) in cells.into_iter().enumerate() {
            let width = columns
                .get(col_idx)
                .map(|c| c.width)
                .unwrap_or(Length::Shrink);
            let color = cell.color.unwrap_or(muted_c);
            r = r.push(
                container(text(cell.text).size(font_size).color(color))
                    .padding([row_pad_v, 4])
                    .width(width),
            );
        }
        let bg = if row_idx % 2 == 1 {
            Some(Background::Color(alt_bg))
        } else {
            None
        };
        grid = grid.push(
            container(r)
                .width(Length::Fill)
                .style(move |_: &Theme| container::Style {
                    background: bg,
                    ..container::Style::default()
                }),
        );
    }

    grid.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sort_state_toggles_and_switches_column() {
        let s = SortState::new(0, SortDir::Asc);
        assert_eq!(s.toggled(0), SortState::new(0, SortDir::Desc));
        assert_eq!(s.toggled(2), SortState::new(2, SortDir::Asc));
    }

    #[test]
    fn sort_indices_orders_asc_and_desc() {
        let data = vec![("R2", 20), ("R1", 10), ("R3", 30)];
        let asc = sort_indices(&data, SortState::new(1, SortDir::Asc), |a, b, col| {
            match col {
                0 => a.0.cmp(b.0),
                _ => a.1.cmp(&b.1),
            }
        });
        assert_eq!(asc, vec![1, 0, 2]);
        let desc = sort_indices(&data, SortState::new(1, SortDir::Desc), |a, b, col| {
            match col {
                0 => a.0.cmp(b.0),
                _ => a.1.cmp(&b.1),
            }
        });
        assert_eq!(desc, vec![2, 0, 1]);
    }
}
