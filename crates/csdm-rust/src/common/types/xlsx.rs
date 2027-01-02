// Ported from: rust-candidate/upstream/cs-demo-manager/src/common/types/xlsx.ts
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportToXlsxProgressPayload {
    pub count: u32,
    pub total_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum XlsxOutputType {
    #[serde(rename = "file")]
    File,
    #[serde(rename = "folder")]
    Folder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportToXlsxSuccessPayload {
    pub output_type: XlsxOutputType,
    pub output_path: String,
}
