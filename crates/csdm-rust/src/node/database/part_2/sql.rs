use serde::{Deserialize, Serialize};
use std::fmt;

/// Typed SQL bind parameter for PostgreSQL `$1`, `$2`, ... parameterized queries.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SqlParam {
    Null,
    Bool(bool),
    I32(i32),
    I64(i64),
    F64(f64),
    Text(String),
    Bytes(Vec<u8>),
    TextArray(Vec<String>),
}

impl From<bool> for SqlParam {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<i32> for SqlParam {
    fn from(value: i32) -> Self {
        Self::I32(value)
    }
}

impl From<i64> for SqlParam {
    fn from(value: i64) -> Self {
        Self::I64(value)
    }
}

impl From<f64> for SqlParam {
    fn from(value: f64) -> Self {
        Self::F64(value)
    }
}

impl From<String> for SqlParam {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<&str> for SqlParam {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl<T: Into<SqlParam>> From<Option<T>> for SqlParam {
    fn from(value: Option<T>) -> Self {
        match value {
            Some(v) => v.into(),
            None => Self::Null,
        }
    }
}

/// A compiled PostgreSQL query string paired with positional bind parameters (`$1..$N`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SqlQuery {
    pub sql: String,
    pub params: Vec<SqlParam>,
}

impl SqlQuery {
    pub fn new(sql: impl Into<String>, params: Vec<SqlParam>) -> Self {
        Self {
            sql: sql.into(),
            params,
        }
    }

    pub fn static_sql(sql: impl Into<String>) -> Self {
        Self {
            sql: sql.into(),
            params: Vec::new(),
        }
    }
}

impl fmt::Display for SqlQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.sql)
    }
}

/// Accumulates SQL bind parameters and generates sequential `$N` placeholders.
#[derive(Debug, Default, Clone)]
pub struct ParamCollector {
    params: Vec<SqlParam>,
}

impl ParamCollector {
    pub fn new() -> Self {
        Self { params: Vec::new() }
    }

    pub fn bind(&mut self, value: impl Into<SqlParam>) -> String {
        self.params.push(value.into());
        format!("${}", self.params.len())
    }

    pub fn bind_in<I, T>(&mut self, values: I) -> String
    where
        I: IntoIterator<Item = T>,
        T: Into<SqlParam>,
    {
        let placeholders: Vec<String> = values.into_iter().map(|v| self.bind(v)).collect();
        format!("({})", placeholders.join(", "))
    }

    pub fn finish(self, sql: impl Into<String>) -> SqlQuery {
        SqlQuery::new(sql, self.params)
    }

    pub fn len(&self) -> usize {
        self.params.len()
    }

    pub fn is_empty(&self) -> bool {
        self.params.is_empty()
    }
}

/// Descriptor for PostgreSQL `COPY <table> (<columns>) FROM STDIN WITH (FORMAT csv, HEADER true)`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyCsvPlan {
    pub table_name: String,
    pub csv_file_path: String,
    pub columns: Vec<String>,
}

impl CopyCsvPlan {
    pub fn new(
        table_name: impl Into<String>,
        csv_file_path: impl Into<String>,
        columns: &[&str],
    ) -> Self {
        Self {
            table_name: table_name.into(),
            csv_file_path: csv_file_path.into(),
            columns: columns.iter().map(|c| (*c).to_owned()).collect(),
        }
    }

    pub fn to_sql(&self) -> String {
        format!(
            "COPY \"{}\" ({}) FROM STDIN WITH (FORMAT csv, HEADER true)",
            self.table_name,
            self.columns
                .iter()
                .map(|c| format!("\"{c}\""))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// Column definition used by pure-Rust DDL migration builders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnDef {
    pub name: String,
    pub data_type: String,
    pub not_null: bool,
    pub primary_key: bool,
    pub unique: bool,
    pub default_expr: Option<String>,
}

impl ColumnDef {
    pub fn new(name: impl Into<String>, data_type: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            data_type: data_type.into(),
            not_null: false,
            primary_key: false,
            unique: false,
            default_expr: None,
        }
    }

    pub fn not_null(mut self) -> Self {
        self.not_null = true;
        self
    }

    pub fn primary_key(mut self) -> Self {
        self.primary_key = true;
        self
    }

    pub fn unique(mut self) -> Self {
        self.unique = true;
        self
    }

    pub fn default_expr(mut self, expr: impl Into<String>) -> Self {
        self.default_expr = Some(expr.into());
        self
    }

    pub fn to_sql(&self) -> String {
        let mut parts = vec![format!("\"{}\" {}", self.name, self.data_type)];
        if self.not_null {
            parts.push("NOT NULL".to_owned());
        }
        if let Some(default) = &self.default_expr {
            parts.push(format!("DEFAULT {default}"));
        }
        if self.primary_key {
            parts.push("PRIMARY KEY".to_owned());
        }
        if self.unique {
            parts.push("UNIQUE".to_owned());
        }
        parts.join(" ")
    }
}

/// Structured PostgreSQL `CREATE TABLE [IF NOT EXISTS]` DDL builder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateTablePlan {
    pub table_name: String,
    pub if_not_exists: bool,
    pub columns: Vec<ColumnDef>,
    pub constraints: Vec<String>,
}

impl CreateTablePlan {
    pub fn new(table_name: impl Into<String>) -> Self {
        Self {
            table_name: table_name.into(),
            if_not_exists: false,
            columns: Vec::new(),
            constraints: Vec::new(),
        }
    }

    pub fn if_not_exists(mut self) -> Self {
        self.if_not_exists = true;
        self
    }

    pub fn column(mut self, column: ColumnDef) -> Self {
        self.columns.push(column);
        self
    }

    pub fn unique_constraint(mut self, name: &str, columns: &[&str]) -> Self {
        let cols = columns
            .iter()
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(", ");
        self.constraints
            .push(format!("CONSTRAINT \"{name}\" UNIQUE ({cols})"));
        self
    }

    pub fn primary_key_constraint(mut self, name: &str, columns: &[&str]) -> Self {
        let cols = columns
            .iter()
            .map(|c| format!("\"{c}\""))
            .collect::<Vec<_>>()
            .join(", ");
        self.constraints
            .push(format!("CONSTRAINT \"{name}\" PRIMARY KEY ({cols})"));
        self
    }

    pub fn to_sql(&self) -> String {
        let mut items: Vec<String> = self.columns.iter().map(ColumnDef::to_sql).collect();
        items.extend(self.constraints.clone());
        let ine = if self.if_not_exists {
            "IF NOT EXISTS "
        } else {
            ""
        };
        format!(
            "CREATE TABLE {ine}\"{}\" ({})",
            self.table_name,
            items.join(", ")
        )
    }
}

/// Checks if a string is blank (empty or whitespace-only), matching upstream `isBlankString`.
pub fn is_blank_string(value: &str) -> bool {
    value.trim().is_empty()
}

/// Formats a `chrono::DateTime<chrono::Utc>` as ISO-8601 UTC with millisecond precision, matching JS `Date.prototype.toISOString()`.
pub fn format_iso_millis(dt: &chrono::DateTime<chrono::Utc>) -> String {
    dt.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn param_collector_binds_sequential_placeholders() {
        let mut params = ParamCollector::new();
        let p1 = params.bind("abc");
        let list = params.bind_in([1_i32, 2, 3]);
        let q = params.finish(format!("SELECT * FROM t WHERE a = {p1} AND b IN {list}"));
        assert_eq!(q.sql, "SELECT * FROM t WHERE a = $1 AND b IN ($2, $3, $4)");
        assert_eq!(q.params.len(), 4);
    }

    #[test]
    fn copy_csv_plan_generates_postgres_copy() {
        let plan = CopyCsvPlan::new("kills", "/tmp/demo_kills.csv", &["tick", "round_number"]);
        assert_eq!(
            plan.to_sql(),
            "COPY \"kills\" (\"tick\", \"round_number\") FROM STDIN WITH (FORMAT csv, HEADER true)"
        );
    }

    #[test]
    fn create_table_plan_formats_ddl() {
        let ddl = CreateTablePlan::new("round_comments")
            .if_not_exists()
            .column(ColumnDef::new("match_checksum", "varchar").not_null())
            .column(ColumnDef::new("number", "integer").not_null())
            .column(ColumnDef::new("comment", "text").not_null().default_expr("''"))
            .primary_key_constraint("round_comments_pkey", &["match_checksum", "number"])
            .to_sql();
        assert_eq!(
            ddl,
            "CREATE TABLE IF NOT EXISTS \"round_comments\" (\"match_checksum\" varchar NOT NULL, \"number\" integer NOT NULL, \"comment\" text NOT NULL DEFAULT '', CONSTRAINT \"round_comments_pkey\" PRIMARY KEY (\"match_checksum\", \"number\"))"
        );
    }

    #[test]
    fn iso_millis_matches_js_format() {
        let dt = chrono::Utc.with_ymd_and_hms(2026, 3, 15, 8, 9, 10).unwrap();
        assert_eq!(format_iso_millis(&dt), "2026-03-15T08:09:10.000Z");
    }
}
