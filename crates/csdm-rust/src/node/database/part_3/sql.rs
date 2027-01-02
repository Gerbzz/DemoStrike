//! Pure-Rust SQL query, DDL, parameter, row, and filter builders for PostgreSQL schemas.
//! Zero external database driver crates are required.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use thiserror::Error;

use super::types::{ColumnId, DemoSource, DemoType, Game, GameMode, RankingFilter};

/// Typed SQL bind parameter compatible with PostgreSQL positional placeholders (`$1`, `$2`, ...).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum SqlParam {
    Null,
    Bool(bool),
    I16(i16),
    I32(i32),
    I64(i64),
    F32(f32),
    F64(f64),
    Text(String),
    TextArray(Vec<String>),
    I32Array(Vec<i32>),
    Bytes(Vec<u8>),
    Timestamp(DateTime<Utc>),
}

impl From<bool> for SqlParam {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}

impl From<i16> for SqlParam {
    fn from(v: i16) -> Self {
        Self::I16(v)
    }
}

impl From<i32> for SqlParam {
    fn from(v: i32) -> Self {
        Self::I32(v)
    }
}

impl From<i64> for SqlParam {
    fn from(v: i64) -> Self {
        Self::I64(v)
    }
}

impl From<f32> for SqlParam {
    fn from(v: f32) -> Self {
        Self::F32(v)
    }
}

impl From<f64> for SqlParam {
    fn from(v: f64) -> Self {
        Self::F64(v)
    }
}

impl From<String> for SqlParam {
    fn from(v: String) -> Self {
        Self::Text(v)
    }
}

impl From<&str> for SqlParam {
    fn from(v: &str) -> Self {
        Self::Text(v.to_owned())
    }
}

impl From<Vec<String>> for SqlParam {
    fn from(v: Vec<String>) -> Self {
        Self::TextArray(v)
    }
}

impl From<Vec<i32>> for SqlParam {
    fn from(v: Vec<i32>) -> Self {
        Self::I32Array(v)
    }
}

impl From<Vec<u8>> for SqlParam {
    fn from(v: Vec<u8>) -> Self {
        Self::Bytes(v)
    }
}

impl From<DateTime<Utc>> for SqlParam {
    fn from(v: DateTime<Utc>) -> Self {
        Self::Timestamp(v)
    }
}

/// Parameterized SQL statement ready for execution or inspection.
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

    pub fn ddl(sql: impl Into<String>) -> Self {
        Self {
            sql: sql.into(),
            params: Vec::new(),
        }
    }

    pub fn param_count(&self) -> usize {
        self.params.len()
    }
}

/// Dynamic SQL builder supporting `$1..$N` placeholders, `WHERE`, `JOIN`, `GROUP BY`, `ORDER BY`, and `LIMIT`.
#[derive(Debug, Clone, Default)]
pub struct QueryBuilder {
    sql: String,
    params: Vec<SqlParam>,
    joins: Vec<String>,
    wheres: Vec<String>,
    group_by: Vec<String>,
    having: Vec<String>,
    order_by: Vec<String>,
    limit: Option<usize>,
}

impl QueryBuilder {
    pub fn new(base_sql: impl Into<String>) -> Self {
        Self {
            sql: base_sql.into(),
            ..Self::default()
        }
    }

    pub fn push_param(&mut self, value: impl Into<SqlParam>) -> String {
        self.params.push(value.into());
        format!("${}", self.params.len())
    }

    pub fn add_join(&mut self, clause: impl Into<String>) -> &mut Self {
        let clause = clause.into();
        if !self.joins.contains(&clause) {
            self.joins.push(clause);
        }
        self
    }

    pub fn add_where(&mut self, predicate: impl Into<String>) -> &mut Self {
        self.wheres.push(predicate.into());
        self
    }

    pub fn where_eq(&mut self, column: &str, value: impl Into<SqlParam>) -> &mut Self {
        let ph = self.push_param(value);
        self.wheres.push(format!("{column} = {ph}"));
        self
    }

    pub fn where_ne(&mut self, column: &str, value: impl Into<SqlParam>) -> &mut Self {
        let ph = self.push_param(value);
        self.wheres.push(format!("{column} != {ph}"));
        self
    }

    pub fn where_gt(&mut self, column: &str, value: impl Into<SqlParam>) -> &mut Self {
        let ph = self.push_param(value);
        self.wheres.push(format!("{column} > {ph}"));
        self
    }

    pub fn where_ge(&mut self, column: &str, value: impl Into<SqlParam>) -> &mut Self {
        let ph = self.push_param(value);
        self.wheres.push(format!("{column} >= {ph}"));
        self
    }

    pub fn where_le(&mut self, column: &str, value: impl Into<SqlParam>) -> &mut Self {
        let ph = self.push_param(value);
        self.wheres.push(format!("{column} <= {ph}"));
        self
    }

    pub fn where_in_strings(&mut self, column: &str, values: &[String]) -> &mut Self {
        if values.is_empty() {
            return self;
        }
        let placeholders: Vec<String> = values.iter().map(|v| self.push_param(v.clone())).collect();
        self.wheres.push(format!("{column} IN ({})", placeholders.join(", ")));
        self
    }

    pub fn where_in_i32(&mut self, column: &str, values: &[i32]) -> &mut Self {
        if values.is_empty() {
            return self;
        }
        let placeholders: Vec<String> = values.iter().map(|v| self.push_param(*v)).collect();
        self.wheres.push(format!("{column} IN ({})", placeholders.join(", ")));
        self
    }

    pub fn where_any_strings(&mut self, column: &str, values: &[String]) -> &mut Self {
        let ph = self.push_param(values.to_vec());
        self.wheres.push(format!("{column} = ANY({ph})"));
        self
    }

    pub fn where_between(&mut self, column: &str, start: impl Into<SqlParam>, end: impl Into<SqlParam>) -> &mut Self {
        let p1 = self.push_param(start);
        let p2 = self.push_param(end);
        self.wheres.push(format!("{column} BETWEEN {p1} AND {p2}"));
        self
    }

    pub fn add_group_by(&mut self, expr: impl Into<String>) -> &mut Self {
        self.group_by.push(expr.into());
        self
    }

    pub fn add_having(&mut self, expr: impl Into<String>) -> &mut Self {
        self.having.push(expr.into());
        self
    }

    pub fn add_order_by(&mut self, expr: impl Into<String>) -> &mut Self {
        self.order_by.push(expr.into());
        self
    }

    pub fn set_limit(&mut self, limit: usize) -> &mut Self {
        self.limit = Some(limit);
        self
    }

    pub fn build(self) -> SqlQuery {
        let mut out = self.sql;
        for join in self.joins {
            let _ = write!(out, " {join}");
        }
        if !self.wheres.is_empty() {
            let _ = write!(out, " WHERE {}", self.wheres.join(" AND "));
        }
        if !self.group_by.is_empty() {
            let _ = write!(out, " GROUP BY {}", self.group_by.join(", "));
        }
        if !self.having.is_empty() {
            let _ = write!(out, " HAVING {}", self.having.join(" AND "));
        }
        if !self.order_by.is_empty() {
            let _ = write!(out, " ORDER BY {}", self.order_by.join(", "));
        }
        if let Some(limit) = self.limit {
            let _ = write!(out, " LIMIT {limit}");
        }
        SqlQuery::new(out, self.params)
    }
}

/// Match filter criteria mirroring `node/database/match/apply-match-filters.ts`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchFilters {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub demo_sources: Vec<DemoSource>,
    pub demo_types: Vec<DemoType>,
    pub games: Vec<Game>,
    pub ranking: Option<RankingFilter>,
    pub game_modes: Vec<GameMode>,
    pub tag_ids: Vec<String>,
    pub max_rounds: Vec<i32>,
}

/// Applies `MatchFilters` to a `QueryBuilder` whose query joins `matches` and `demos`.
pub fn apply_match_filters(builder: &mut QueryBuilder, filters: &MatchFilters) {
    if let (Some(start), Some(end)) = (&filters.start_date, &filters.end_date) {
        builder.where_between("demos.date", start.clone(), end.clone());
    }

    if let Some(ranking) = filters.ranking
        && ranking != RankingFilter::All
    {
        builder.where_eq("matches.is_ranked", ranking == RankingFilter::Ranked);
    }

    if !filters.demo_sources.is_empty() {
        let sources: Vec<String> = filters.demo_sources.iter().map(|s| s.as_str().to_owned()).collect();
        builder.where_in_strings("demos.source", &sources);
    }

    if !filters.games.is_empty() {
        let games: Vec<String> = filters.games.iter().map(|g| g.as_str().to_owned()).collect();
        builder.where_in_strings("demos.game", &games);
    }

    if !filters.demo_types.is_empty() {
        let types: Vec<String> = filters.demo_types.iter().map(|t| t.as_str().to_owned()).collect();
        builder.where_in_strings("demos.type", &types);
    }

    if !filters.game_modes.is_empty() {
        let modes: Vec<String> = filters.game_modes.iter().map(|m| m.as_str().to_owned()).collect();
        builder.where_in_strings("matches.game_mode_str", &modes);
    }

    if !filters.max_rounds.is_empty() {
        builder.where_in_i32("matches.max_rounds", &filters.max_rounds);
    }

    if !filters.tag_ids.is_empty() {
        builder.add_join("LEFT JOIN checksum_tags ON checksum_tags.checksum = matches.checksum");
        builder.where_in_strings("checksum_tags.tag_id", &filters.tag_ids);
    }
}

/// Errors produced when decoding or querying database rows.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DbError {
    #[error("missing column `{column}`")]
    MissingColumn { column: String },
    #[error("type mismatch for column `{column}`: expected {expected}, found {found}")]
    TypeMismatch {
        column: String,
        expected: &'static str,
        found: &'static str,
    },
    #[error("invalid enum value `{value}` for column `{column}`")]
    InvalidEnumValue { column: String, value: String },
    #[error("player not found")]
    PlayerNotFound,
    #[error("query execution error: {0}")]
    Query(String),
}

/// Dynamically typed row cell value for generic pure-Rust row mapping and testing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RowValue {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    TextArray(Vec<String>),
    Bytes(Vec<u8>),
}

impl RowValue {
    fn type_name(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Bool(_) => "bool",
            Self::Int(_) => "int",
            Self::Float(_) => "float",
            Self::Text(_) => "text",
            Self::TextArray(_) => "text[]",
            Self::Bytes(_) => "bytea",
        }
    }
}

/// Name-indexed row representation returned by abstract query executors.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DbRow {
    values: BTreeMap<String, RowValue>,
}

impl DbRow {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with(mut self, column: impl Into<String>, value: RowValue) -> Self {
        self.values.insert(column.into(), value);
        self
    }

    pub fn insert(&mut self, column: impl Into<String>, value: RowValue) {
        self.values.insert(column.into(), value);
    }

    pub fn get(&self, column: &str) -> Option<&RowValue> {
        self.values.get(column)
    }

    pub fn get_column_id(&self, column: &str) -> Result<ColumnId, DbError> {
        match self.get(column) {
            Some(RowValue::Int(i)) => Ok(ColumnId::Number(*i)),
            Some(RowValue::Text(s)) => Ok(ColumnId::Text(s.clone())),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "column id (int or text)",
                found: other.type_name(),
            }),
            None => Err(DbError::MissingColumn {
                column: column.to_owned(),
            }),
        }
    }

    pub fn get_string(&self, column: &str) -> Result<String, DbError> {
        match self.get(column) {
            Some(RowValue::Text(s)) => Ok(s.clone()),
            Some(RowValue::Int(i)) => Ok(i.to_string()),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "text",
                found: other.type_name(),
            }),
            None => Err(DbError::MissingColumn {
                column: column.to_owned(),
            }),
        }
    }

    pub fn get_opt_string(&self, column: &str) -> Result<Option<String>, DbError> {
        match self.get(column) {
            Some(RowValue::Null) | None => Ok(None),
            Some(RowValue::Text(s)) => Ok(Some(s.clone())),
            Some(RowValue::Int(i)) => Ok(Some(i.to_string())),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "nullable text",
                found: other.type_name(),
            }),
        }
    }

    pub fn get_bool(&self, column: &str) -> Result<bool, DbError> {
        match self.get(column) {
            Some(RowValue::Bool(b)) => Ok(*b),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "bool",
                found: other.type_name(),
            }),
            None => Err(DbError::MissingColumn {
                column: column.to_owned(),
            }),
        }
    }

    pub fn get_opt_bool(&self, column: &str) -> Result<Option<bool>, DbError> {
        match self.get(column) {
            Some(RowValue::Null) | None => Ok(None),
            Some(RowValue::Bool(b)) => Ok(Some(*b)),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "nullable bool",
                found: other.type_name(),
            }),
        }
    }

    pub fn get_i64(&self, column: &str) -> Result<i64, DbError> {
        match self.get(column) {
            Some(RowValue::Int(i)) => Ok(*i),
            Some(RowValue::Text(s)) => s.parse::<i64>().map_err(|_| DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "int",
                found: "non-numeric text",
            }),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "int",
                found: other.type_name(),
            }),
            None => Err(DbError::MissingColumn {
                column: column.to_owned(),
            }),
        }
    }

    pub fn get_opt_i64(&self, column: &str) -> Result<Option<i64>, DbError> {
        match self.get(column) {
            Some(RowValue::Null) | None => Ok(None),
            Some(RowValue::Int(i)) => Ok(Some(*i)),
            Some(RowValue::Text(s)) => s.parse::<i64>().map(Some).map_err(|_| DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "nullable int",
                found: "non-numeric text",
            }),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "nullable int",
                found: other.type_name(),
            }),
        }
    }

    pub fn get_i32(&self, column: &str) -> Result<i32, DbError> {
        let value = self.get_i64(column)?;
        i32::try_from(value).map_err(|_| DbError::TypeMismatch {
            column: column.to_owned(),
            expected: "i32",
            found: "out-of-range int",
        })
    }

    pub fn get_f64(&self, column: &str) -> Result<f64, DbError> {
        match self.get(column) {
            Some(RowValue::Float(f)) => Ok(*f),
            Some(RowValue::Int(i)) => Ok(*i as f64),
            Some(RowValue::Text(s)) => s.parse::<f64>().map_err(|_| DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "float",
                found: "non-numeric text",
            }),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "float",
                found: other.type_name(),
            }),
            None => Err(DbError::MissingColumn {
                column: column.to_owned(),
            }),
        }
    }

    pub fn get_opt_f64(&self, column: &str) -> Result<Option<f64>, DbError> {
        match self.get(column) {
            Some(RowValue::Null) | None => Ok(None),
            Some(RowValue::Float(f)) => Ok(Some(*f)),
            Some(RowValue::Int(i)) => Ok(Some(*i as f64)),
            Some(RowValue::Text(s)) => s.parse::<f64>().map(Some).map_err(|_| DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "nullable float",
                found: "non-numeric text",
            }),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "nullable float",
                found: other.type_name(),
            }),
        }
    }

    pub fn get_bytes(&self, column: &str) -> Result<Vec<u8>, DbError> {
        match self.get(column) {
            Some(RowValue::Bytes(bytes)) => Ok(bytes.clone()),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "bytea",
                found: other.type_name(),
            }),
            None => Err(DbError::MissingColumn {
                column: column.to_owned(),
            }),
        }
    }

    pub fn get_text_array(&self, column: &str) -> Result<Vec<String>, DbError> {
        match self.get(column) {
            Some(RowValue::TextArray(arr)) => Ok(arr.clone()),
            Some(other) => Err(DbError::TypeMismatch {
                column: column.to_owned(),
                expected: "text[]",
                found: other.type_name(),
            }),
            None => Err(DbError::MissingColumn {
                column: column.to_owned(),
            }),
        }
    }
}

/// Abstract synchronous query executor so callers can plug in any PostgreSQL backend or mock.
pub trait SqlExecutor {
    fn query_all(&self, query: &SqlQuery) -> Result<Vec<DbRow>, DbError>;

    fn query_one_opt(&self, query: &SqlQuery) -> Result<Option<DbRow>, DbError> {
        Ok(self.query_all(query)?.into_iter().next())
    }

    fn execute(&mut self, query: &SqlQuery) -> Result<u64, DbError>;

    fn has_column(&self, table: &str, column: &str) -> Result<bool, DbError>;
}

/// Column definition for structured PostgreSQL DDL generation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColumnDef {
    pub name: String,
    pub data_type: String,
    pub not_null: bool,
    pub primary_key: bool,
    pub unique: bool,
    pub default_expr: Option<String>,
    pub check_expr: Option<String>,
    pub generated_stored_expr: Option<String>,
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
            check_expr: None,
            generated_stored_expr: None,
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

    pub fn default_to(mut self, expr: impl Into<String>) -> Self {
        self.default_expr = Some(expr.into());
        self
    }

    pub fn check(mut self, expr: impl Into<String>) -> Self {
        self.check_expr = Some(expr.into());
        self
    }

    pub fn generated_stored(mut self, expr: impl Into<String>) -> Self {
        self.generated_stored_expr = Some(expr.into());
        self
    }

    pub fn to_sql(&self) -> String {
        let mut out = format!("\"{}\" {}", self.name, self.data_type);
        if let Some(ref expr) = self.generated_stored_expr {
            let _ = write!(out, " GENERATED ALWAYS AS ({expr}) STORED");
        }
        if let Some(ref default_expr) = self.default_expr {
            let _ = write!(out, " DEFAULT {default_expr}");
        }
        if self.not_null {
            out.push_str(" NOT NULL");
        }
        if self.unique {
            out.push_str(" UNIQUE");
        }
        if self.primary_key {
            out.push_str(" PRIMARY KEY");
        }
        if let Some(ref check_expr) = self.check_expr {
            let _ = write!(out, " CHECK ({check_expr})");
        }
        out
    }
}

/// Foreign key constraint definition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ForeignKeyDef {
    pub name: String,
    pub columns: Vec<String>,
    pub ref_table: String,
    pub ref_columns: Vec<String>,
    pub on_delete: Option<String>,
}

impl ForeignKeyDef {
    pub fn cascade(
        name: impl Into<String>,
        columns: &[&str],
        ref_table: impl Into<String>,
        ref_columns: &[&str],
    ) -> Self {
        Self {
            name: name.into(),
            columns: columns.iter().map(|s| (*s).to_owned()).collect(),
            ref_table: ref_table.into(),
            ref_columns: ref_columns.iter().map(|s| (*s).to_owned()).collect(),
            on_delete: Some("CASCADE".to_owned()),
        }
    }

    pub fn to_sql(&self) -> String {
        let cols = quote_ident_list(&self.columns);
        let ref_cols = quote_ident_list(&self.ref_columns);
        let mut out = format!(
            "CONSTRAINT \"{}\" FOREIGN KEY ({cols}) REFERENCES \"{}\" ({ref_cols})",
            self.name, self.ref_table
        );
        if let Some(ref action) = self.on_delete {
            let _ = write!(out, " ON DELETE {action}");
        }
        out
    }
}

/// Structured PostgreSQL `CREATE TABLE` DDL specification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateTableDef {
    pub table: String,
    pub if_not_exists: bool,
    pub columns: Vec<ColumnDef>,
    pub primary_key_constraint: Option<(String, Vec<String>)>,
    pub unique_constraints: Vec<(String, Vec<String>)>,
    pub foreign_keys: Vec<ForeignKeyDef>,
}

impl CreateTableDef {
    pub fn new(table: impl Into<String>, if_not_exists: bool) -> Self {
        Self {
            table: table.into(),
            if_not_exists,
            columns: Vec::new(),
            primary_key_constraint: None,
            unique_constraints: Vec::new(),
            foreign_keys: Vec::new(),
        }
    }

    pub fn column(mut self, col: ColumnDef) -> Self {
        self.columns.push(col);
        self
    }

    pub fn primary_key(mut self, name: impl Into<String>, cols: &[&str]) -> Self {
        self.primary_key_constraint = Some((name.into(), cols.iter().map(|s| (*s).to_owned()).collect()));
        self
    }

    pub fn unique(mut self, name: impl Into<String>, cols: &[&str]) -> Self {
        self.unique_constraints
            .push((name.into(), cols.iter().map(|s| (*s).to_owned()).collect()));
        self
    }

    pub fn foreign_key(mut self, fk: ForeignKeyDef) -> Self {
        self.foreign_keys.push(fk);
        self
    }

    pub fn to_sql(&self) -> String {
        let mut parts: Vec<String> = self.columns.iter().map(ColumnDef::to_sql).collect();
        if let Some((ref name, ref cols)) = self.primary_key_constraint {
            parts.push(format!("CONSTRAINT \"{name}\" PRIMARY KEY ({})", quote_ident_list(cols)));
        }
        for (name, cols) in &self.unique_constraints {
            parts.push(format!("CONSTRAINT \"{name}\" UNIQUE ({})", quote_ident_list(cols)));
        }
        for fk in &self.foreign_keys {
            parts.push(fk.to_sql());
        }
        let ine = if self.if_not_exists { "IF NOT EXISTS " } else { "" };
        format!("CREATE TABLE {ine}\"{}\" ({})", self.table, parts.join(", "))
    }
}

pub fn create_index_sql(
    name: &str,
    table: &str,
    columns: &[&str],
    if_not_exists: bool,
    where_clause: Option<&str>,
) -> String {
    let ine = if if_not_exists { "IF NOT EXISTS " } else { "" };
    let cols = columns
        .iter()
        .map(|c| format!("\"{c}\""))
        .collect::<Vec<_>>()
        .join(", ");
    match where_clause {
        Some(cond) => format!("CREATE INDEX {ine}\"{name}\" ON \"{table}\" ({cols}) WHERE {cond}"),
        None => format!("CREATE INDEX {ine}\"{name}\" ON \"{table}\" ({cols})"),
    }
}

pub fn drop_index_sql(name: &str, if_exists: bool) -> String {
    let ie = if if_exists { "IF EXISTS " } else { "" };
    format!("DROP INDEX {ie}\"{name}\"")
}

pub fn drop_table_sql(name: &str, if_exists: bool) -> String {
    let ie = if if_exists { "IF EXISTS " } else { "" };
    format!("DROP TABLE {ie}\"{name}\"")
}

pub fn alter_table_drop_columns_sql(table: &str, columns: &[&str]) -> String {
    let drops = columns
        .iter()
        .map(|c| format!("DROP COLUMN \"{c}\""))
        .collect::<Vec<_>>()
        .join(", ");
    format!("ALTER TABLE \"{table}\" {drops}")
}

pub fn alter_table_add_column_sql(table: &str, column: &ColumnDef) -> String {
    format!("ALTER TABLE \"{table}\" ADD COLUMN {}", column.to_sql())
}

fn quote_ident_list(cols: &[String]) -> String {
    cols.iter()
        .map(|c| format!("\"{c}\""))
        .collect::<Vec<_>>()
        .join(", ")
}
