//! Reading a spreadsheet an author wants to import: Excel, `OpenDocument` or CSV.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use calamine::{Data, Reader, open_workbook_auto};

use crate::error::StorageError;

/// Larger files are refused: a cast fits in a fraction of this.
const MAX_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sheet {
    pub name: String,
    pub headers: Vec<String>,
    /// Header to cell, for the rows that have anything in them.
    pub rows: Vec<BTreeMap<String, String>>,
}

fn sheet(name: &str, mut lines: impl Iterator<Item = Vec<String>>) -> Option<Sheet> {
    let filled = |line: &Vec<String>| line.iter().any(|cell| !cell.trim().is_empty());
    let headers: Vec<String> = lines
        .find(filled)?
        .iter()
        .map(|header| header.trim().to_owned())
        .collect();
    let rows = lines
        .filter(filled)
        .map(|line| {
            headers
                .iter()
                .zip(line)
                .filter(|(header, cell)| !header.is_empty() && !cell.trim().is_empty())
                .map(|(header, cell)| (header.clone(), cell.trim().to_owned()))
                .collect()
        })
        .collect();
    Some(Sheet {
        name: name.to_owned(),
        headers: headers.into_iter().filter(|h| !h.is_empty()).collect(),
        rows,
    })
}

fn text(cell: &Data) -> String {
    match cell {
        // Excel keeps whole numbers as floats; `24.0` is an age of 24.
        Data::Float(number) => number.to_string(),
        Data::Empty | Data::Error(_) => String::new(),
        other => other.to_string(),
    }
}

/// Every sheet of the file that has a header row. A CSV file is one sheet.
pub fn read_spreadsheet(path: &Path) -> Result<Vec<Sheet>, StorageError> {
    let unreadable = |reason: String| StorageError::UnreadableSpreadsheet(reason);
    let size = fs::metadata(path)
        .map_err(|error| StorageError::io(path, error))?
        .len();
    if size > MAX_BYTES {
        return Err(unreadable("the file is larger than 20 MB".to_owned()));
    }
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_lowercase();

    if extension == "csv" {
        let content = fs::read_to_string(path).map_err(|error| StorageError::io(path, error))?;
        let content = content.trim_start_matches('\u{feff}');
        let first = content.lines().next().unwrap_or_default();
        // Spreadsheets in locales with a decimal comma export with semicolons.
        let delimiter = if first.matches(';').count() > first.matches(',').count() {
            b';'
        } else {
            b','
        };
        let mut reader = csv::ReaderBuilder::new()
            .delimiter(delimiter)
            .has_headers(false)
            .flexible(true)
            .from_reader(content.as_bytes());
        let lines = reader
            .records()
            .map(|record| record.map(|r| r.iter().map(str::to_owned).collect::<Vec<_>>()))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| unreadable(error.to_string()))?;
        let name = path.file_stem().and_then(|stem| stem.to_str());
        return Ok(sheet(name.unwrap_or("CSV"), lines.into_iter())
            .into_iter()
            .collect());
    }

    let mut book = open_workbook_auto(path).map_err(|error| unreadable(error.to_string()))?;
    let mut sheets = Vec::new();
    for name in book.sheet_names() {
        let range = book
            .worksheet_range(&name)
            .map_err(|error| unreadable(error.to_string()))?;
        let lines = range.rows().map(|row| row.iter().map(text).collect());
        sheets.extend(sheet(&name, lines));
    }
    Ok(sheets)
}
