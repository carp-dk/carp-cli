// Copyright (c) 2026 Copenhagen Research Platform
// All rights reserved.
//
// Authors: Alireza Hajebrahimi (support@carp.dk)
//
// This file is part of CARP CLI.
// Unauthorized copying, modification, or distribution is prohibited.

//! The overlay for choosing a value from a list.
//!
//! Opened on any field whose value comes from somewhere other than the
//! keyboard: a fixed set of options, a device or task kind to create, or the
//! protocol's own devices and tasks. It filters as you type.

/// One row of a picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// What is stored when this row is chosen.
    pub value: String,
    /// What is shown as the row's main text.
    pub label: String,
    /// Secondary text describing what an option means.
    pub detail: String,
}

impl Row {
    pub fn new(
        value: impl Into<String>,
        label: impl Into<String>,
        detail: impl Into<String>,
    ) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            detail: detail.into(),
        }
    }
}

/// An open picker overlay.
#[derive(Debug, Clone)]
pub struct Picker {
    /// What the overlay calls itself.
    pub title: String,
    /// Every row, before filtering.
    pub rows: Vec<Row>,
    /// Indices into `rows` that pass the filter.
    pub visible: Vec<usize>,
    pub filter: String,
    /// Index into `visible`.
    pub selected: usize,
}

impl Picker {
    /// A picker over `rows`, with `current` selected if it is among them.
    pub fn new(title: impl Into<String>, rows: Vec<Row>, current: &str) -> Self {
        let mut picker = Self {
            title: title.into(),
            rows,
            visible: Vec::new(),
            filter: String::new(),
            selected: 0,
        };
        picker.refilter();
        if let Some(position) = picker
            .visible
            .iter()
            .position(|index| picker.rows[*index].value == current)
        {
            picker.selected = position;
        }
        picker
    }

    /// Recompute the visible rows for the current filter.
    pub fn refilter(&mut self) {
        let needle = self.filter.trim().to_lowercase();
        self.visible = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                needle.is_empty()
                    || row.value.to_lowercase().contains(&needle)
                    || row.label.to_lowercase().contains(&needle)
            })
            .map(|(index, _)| index)
            .collect();
        self.selected = self.selected.min(self.visible.len().saturating_sub(1));
    }

    pub fn push(&mut self, character: char) {
        self.filter.push(character);
        self.refilter();
    }

    pub fn backspace(&mut self) {
        self.filter.pop();
        self.refilter();
    }

    pub fn clear_filter(&mut self) {
        self.filter.clear();
        self.refilter();
    }

    /// Move the cursor by `delta`, stopping at the ends.
    pub fn move_selection(&mut self, delta: isize) {
        if self.visible.is_empty() {
            self.selected = 0;
            return;
        }
        let last = self.visible.len() as isize - 1;
        let next = (self.selected as isize)
            .saturating_add(delta)
            .clamp(0, last);
        self.selected = next as usize;
    }

    /// The row under the cursor.
    pub fn selected_row(&self) -> Option<&Row> {
        self.rows.get(*self.visible.get(self.selected)?)
    }

    /// The value the picker settles on.
    pub fn resolve(&self) -> Option<String> {
        self.selected_row().map(|row| row.value.clone())
    }
}

#[cfg(test)]
mod tests;
