// Ported from: rust-candidate/upstream/cs-demo-manager/src/node/xlsx/workbook.ts

use std::fs;
use std::io;
use std::path::Path;
use chrono::NaiveDate;
use thiserror::Error;
use super::CellValue;

/// Errors emitted while constructing or writing an OOXML `.xlsx` workbook.
#[derive(Debug, Error)]
pub enum WorkbookError {
    #[error("Sheet with name {0} already exists")]
    DuplicateSheet(String),

    #[error("Sheet with name {0} doesn't exists, did you forget to call addSheet()?")]
    SheetNotFound(String),

    #[error("I/O error writing workbook: {0}")]
    Io(#[from] io::Error),
}

/// Internal sheet XML buffer inside `Workbook`.
#[derive(Debug, Clone)]
struct SheetBuffer {
    name: String,
    xml: String,
    row_count: usize,
    closed: bool,
}

const WORKSHEET_XML_OPEN: &str = concat!(
    r#"<?xml version="1.0"?>"#,
    r#"<worksheet mc:Ignorable="x14ac" "#,
    r#"xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" "#,
    r#"xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" "#,
    r#"xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" "#,
    r#"xmlns:x14ac="http://schemas.microsoft.com/office/spreadsheetml/2009/9/ac">"#,
    r#"<sheetData>"#
);

const WORKSHEET_XML_CLOSE: &str = "</sheetData></worksheet>";

/// Pure-Rust OOXML XLSX generator ported from `node/xlsx/workbook.ts`.
/// Emits inline strings (`t="inlineStr"`), numeric cells (`t="n"`), exact OOXML manifest XMLs,
/// and packages the final `.xlsx` using a pure-`std` ZIP archive writer (STORE method + CRC-32).
#[derive(Debug, Default, Clone)]
pub struct Workbook {
    sheets: Vec<SheetBuffer>,
}

impl Workbook {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn sheet_names(&self) -> Vec<&str> {
        self.sheets.iter().map(|s| s.name.as_str()).collect()
    }

    pub fn sheet_row_count(&self, sheet_name: &str) -> Option<usize> {
        self.sheets
            .iter()
            .find(|s| s.name == sheet_name)
            .map(|s| s.row_count.saturating_sub(1))
    }

    pub fn add_sheet(&mut self, name: &str) -> Result<(), WorkbookError> {
        if self.sheets.iter().any(|sheet| sheet.name == name) {
            return Err(WorkbookError::DuplicateSheet(name.to_string()));
        }

        self.sheets.push(SheetBuffer {
            name: name.to_string(),
            xml: WORKSHEET_XML_OPEN.to_string(),
            row_count: 1,
            closed: false,
        });
        Ok(())
    }

    pub fn add_row_to_sheet(
        &mut self,
        sheet_name: &str,
        cells: &[CellValue],
    ) -> Result<(), WorkbookError> {
        let Some(sheet) = self.sheets.iter_mut().find(|s| s.name == sheet_name) else {
            return Err(WorkbookError::SheetNotFound(sheet_name.to_string()));
        };

        let row_num = sheet.row_count;
        sheet.xml.push_str(&format!(r#"<row r="{row_num}">"#));

        for (cell_index, cell) in cells.iter().enumerate() {
            let letter = get_column_letter_from_column_number(cell_index + 1);
            match cell {
                CellValue::Integer(n) => {
                    sheet
                        .xml
                        .push_str(&format!(r#"<c r="{letter}{row_num}" t="n"><v>{n}</v></c>"#));
                }
                CellValue::Float(f) => {
                    let formatted = format_js_number(*f);
                    sheet.xml.push_str(&format!(
                        r#"<c r="{letter}{row_num}" t="n"><v>{formatted}</v></c>"#
                    ));
                }
                CellValue::Boolean(b) => {
                    let v = u8::from(*b);
                    sheet.xml.push_str(&format!(
                        r#"<c r="{letter}{row_num}" t="inlineStr"><is><t>{v}</t></is></c>"#
                    ));
                }
                CellValue::Date(d) => {
                    let formatted = format_date(*d);
                    sheet.xml.push_str(&format!(
                        r#"<c r="{letter}{row_num}" t="inlineStr"><is><t>{formatted}</t></is></c>"#
                    ));
                }
                CellValue::String(s) => {
                    let sanitized = sanitize_xml_string(s);
                    sheet.xml.push_str(&format!(
                        r#"<c r="{letter}{row_num}" t="inlineStr"><is><t>{sanitized}</t></is></c>"#
                    ));
                }
            }
        }

        sheet.xml.push_str("</row>");
        sheet.row_count += 1;
        Ok(())
    }

    /// Returns the complete `[Content_Types].xml` contents.
    pub fn build_content_types_xml(&self) -> String {
        let mut xml = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default ContentType="application/xml" Extension="xml"/><Default ContentType="application/vnd.openxmlformats-package.relationships+xml" Extension="rels"/><Override ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml" PartName="/xl/workbook.xml"/>"#,
        );
        for i in 1..=self.sheets.len() {
            xml.push_str(&format!(
                r#"<Override ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml" PartName="/xl/worksheets/sheet{i}.xml"/>"#
            ));
        }
        xml.push_str("</Types>");
        xml
    }

    /// Returns `_rels/.rels`.
    pub fn build_root_relations_xml(&self) -> String {
        String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Target="xl/workbook.xml" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"/></Relationships>"#,
        )
    }

    /// Returns `xl/workbook.xml`.
    pub fn build_workbook_xml(&self) -> String {
        let mut xml = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?><workbook mc:Ignorable="x15" xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:x15="http://schemas.microsoft.com/office/spreadsheetml/2010/11/main"><sheets>"#,
        );
        for (idx, sheet) in self.sheets.iter().enumerate() {
            let id = idx + 1;
            let name = sanitize_xml_string(&sheet.name);
            xml.push_str(&format!(
                r#"<sheet name="{name}" r:id="rId{id}" sheetId="{id}"/>"#
            ));
        }
        xml.push_str("</sheets></workbook>");
        xml
    }

    /// Returns `xl/_rels/workbook.xml.rels`.
    pub fn build_workbook_relations_xml(&self) -> String {
        let mut xml = String::from(
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
        );
        for i in 1..=self.sheets.len() {
            xml.push_str(&format!(
                r#"<Relationship Id="rId{i}" Target="worksheets/sheet{i}.xml" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet"/>"#
            ));
        }
        xml.push_str("</Relationships>");
        xml
    }

    /// Returns finalized XML for the sheet with name `sheet_name`.
    pub fn get_sheet_xml(&self, sheet_name: &str) -> Option<String> {
        let sheet = self.sheets.iter().find(|s| s.name == sheet_name)?;
        if sheet.closed {
            Some(sheet.xml.clone())
        } else {
            let mut full = sheet.xml.clone();
            full.push_str(WORKSHEET_XML_CLOSE);
            Some(full)
        }
    }

    /// Builds all OOXML archive entries as `(archive_path, bytes)` pairs.
    pub fn to_ooxml_entries(&mut self) -> Vec<(String, Vec<u8>)> {
        for sheet in &mut self.sheets {
            if !sheet.closed {
                sheet.xml.push_str(WORKSHEET_XML_CLOSE);
                sheet.closed = true;
            }
        }

        let mut entries = vec![
            ("[Content_Types].xml".to_string(), self.build_content_types_xml().into_bytes()),
            ("_rels/.rels".to_string(), self.build_root_relations_xml().into_bytes()),
            ("xl/workbook.xml".to_string(), self.build_workbook_xml().into_bytes()),
            (
                "xl/_rels/workbook.xml.rels".to_string(),
                self.build_workbook_relations_xml().into_bytes(),
            ),
        ];

        for (idx, sheet) in self.sheets.iter().enumerate() {
            entries.push((
                format!("xl/worksheets/sheet{}.xml", idx + 1),
                sheet.xml.as_bytes().to_vec(),
            ));
        }

        entries
    }

    /// Serializes the workbook into a valid `.xlsx` ZIP archive in memory (zero external crates).
    pub fn to_xlsx_bytes(&mut self) -> Vec<u8> {
        let entries = self.to_ooxml_entries();
        build_store_zip(&entries)
    }

    /// Writes the finalized `.xlsx` file to `destination_path` (`Workbook.write`).
    pub fn write(&mut self, destination_path: &Path) -> Result<(), WorkbookError> {
        if let Some(parent) = destination_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let bytes = self.to_xlsx_bytes();
        fs::write(destination_path, bytes)?;
        self.release();
        Ok(())
    }

    /// Clears internal buffers (`Workbook.release`).
    pub fn release(&mut self) {
        self.sheets.clear();
    }
}

/// Converts a 1-based column index into an Excel column letter (`1 -> "A"`, `26 -> "Z"`, `27 -> "AA"`).
pub fn get_column_letter_from_column_number(column_number: usize) -> String {
    let mut column_name = String::new();
    let mut remaining = column_number;
    while remaining > 0 {
        let modulo = (remaining - 1) % 26;
        let ch = char::from(b'A' + modulo as u8);
        column_name.insert(0, ch);
        remaining = (remaining - 1 - modulo) / 26;
    }
    column_name
}

/// Sanitizes XML text matching `workbook.ts`:
/// escapes `&` unless already part of an entity `&[^ &;]*;`, plus `<`, `>`, `"`.
pub fn sanitize_xml_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let ch = input[i..].chars().next().expect("valid char");
        let ch_len = ch.len_utf8();
        match ch {
            '&' => {
                // Check if this starts an existing entity `&[^ &;]*;`
                let rest = &input[i + 1..];
                let is_existing_entity = rest
                    .find(';')
                    .is_some_and(|semi_idx| {
                        let entity_body = &rest[..semi_idx];
                        !entity_body.contains(' ') && !entity_body.contains('&')
                    });
                if is_existing_entity {
                    out.push('&');
                } else {
                    out.push_str("&amp;");
                }
            }
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            other => out.push(other),
        }
        i += ch_len;
    }

    out
}

/// Formats a `NaiveDate` as `YYYY-MM-DD`, matching `date.toLocaleDateString('fr-CA')`.
pub fn format_date(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

fn format_js_number(value: f64) -> String {
    if value.fract() == 0.0 && value.is_finite() && value.abs() < (i64::MAX as f64) {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

/// Pure-`std` IEEE 802.3 CRC-32 for ZIP headers.
fn crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Packages files into a standards-compliant uncompressed (method 0 / STORE) ZIP archive.
fn build_store_zip(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut archive = Vec::new();
    let mut central_directory = Vec::new();

    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        let checksum = crc32(data);
        let size = data.len() as u32;
        let local_header_offset = archive.len() as u32;

        // Local file header (PK\x03\x04)
        archive.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        archive.extend_from_slice(&20u16.to_le_bytes()); // version needed: 2.0
        archive.extend_from_slice(&0u16.to_le_bytes()); // flags
        archive.extend_from_slice(&0u16.to_le_bytes()); // compression: STORE
        archive.extend_from_slice(&0u16.to_le_bytes()); // mod time
        archive.extend_from_slice(&0u16.to_le_bytes()); // mod date
        archive.extend_from_slice(&checksum.to_le_bytes());
        archive.extend_from_slice(&size.to_le_bytes());
        archive.extend_from_slice(&size.to_le_bytes());
        archive.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        archive.extend_from_slice(&0u16.to_le_bytes()); // extra len
        archive.extend_from_slice(name_bytes);
        archive.extend_from_slice(data);

        // Central directory header (PK\x01\x02)
        central_directory.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central_directory.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central_directory.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // flags
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // compression: STORE
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // mod time
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // mod date
        central_directory.extend_from_slice(&checksum.to_le_bytes());
        central_directory.extend_from_slice(&size.to_le_bytes());
        central_directory.extend_from_slice(&size.to_le_bytes());
        central_directory.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // extra len
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // comment len
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // disk start
        central_directory.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        central_directory.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        central_directory.extend_from_slice(&local_header_offset.to_le_bytes());
        central_directory.extend_from_slice(name_bytes);
    }

    let cd_offset = archive.len() as u32;
    let cd_size = central_directory.len() as u32;
    let entry_count = entries.len() as u16;
    archive.extend_from_slice(&central_directory);

    // End of central directory record (PK\x05\x06)
    archive.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    archive.extend_from_slice(&0u16.to_le_bytes()); // disk number
    archive.extend_from_slice(&0u16.to_le_bytes()); // disk with cd
    archive.extend_from_slice(&entry_count.to_le_bytes());
    archive.extend_from_slice(&entry_count.to_le_bytes());
    archive.extend_from_slice(&cd_size.to_le_bytes());
    archive.extend_from_slice(&cd_offset.to_le_bytes());
    archive.extend_from_slice(&0u16.to_le_bytes()); // comment len

    archive
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_letters_and_xml_sanitization_match_excel_and_upstream() {
        assert_eq!(get_column_letter_from_column_number(1), "A");
        assert_eq!(get_column_letter_from_column_number(26), "Z");
        assert_eq!(get_column_letter_from_column_number(27), "AA");
        assert_eq!(get_column_letter_from_column_number(52), "AZ");
        assert_eq!(get_column_letter_from_column_number(53), "BA");

        assert_eq!(
            sanitize_xml_string(r#"A & B <tag> "quoted" &amp; ok"#),
            "A &amp; B &lt;tag&gt; &quot;quoted&quot; &amp; ok"
        );
        assert_eq!(
            format_date(NaiveDate::from_ymd_opt(2026, 3, 9).expect("date")),
            "2026-03-09"
        );
    }

    #[test]
    fn workbook_emits_ooxml_and_valid_zip_signature() {
        let mut wb = Workbook::new();
        wb.add_sheet("General").expect("add sheet");
        assert!(matches!(
            wb.add_sheet("General"),
            Err(WorkbookError::DuplicateSheet(_))
        ));
        wb.add_row_to_sheet(
            "General",
            &[
                CellValue::from("mirage"),
                CellValue::from(16),
                CellValue::from(true),
                CellValue::Date(NaiveDate::from_ymd_opt(2026, 1, 15).expect("date")),
            ],
        )
        .expect("row");

        let xml = wb.get_sheet_xml("General").expect("xml");
        assert!(xml.contains(r#"<c r="A1" t="inlineStr"><is><t>mirage</t></is></c>"#));
        assert!(xml.contains(r#"<c r="B1" t="n"><v>16</v></c>"#));
        assert!(xml.contains(r#"<c r="C1" t="inlineStr"><is><t>1</t></is></c>"#));
        assert!(xml.contains(r#"<c r="D1" t="inlineStr"><is><t>2026-01-15</t></is></c>"#));

        let zip_bytes = wb.to_xlsx_bytes();
        assert_eq!(&zip_bytes[0..4], b"PK\x03\x04");
        assert!(zip_bytes.windows(19).any(|w| w == b"[Content_Types].xml"));
        assert!(zip_bytes.windows(25).any(|w| w == b"xl/worksheets/sheet1.xml\x50") || zip_bytes.windows(24).any(|w| w == b"xl/worksheets/sheet1.xml"));
    }
}
