// Self-contained parameterized PostgreSQL SQL query builder for `node/database/part_4`.
// Models Kysely-style queries (CTEs, SELECT/INSERT/UPDATE/DELETE, JOINs, filters, ON CONFLICT).

use serde::{Deserialize, Serialize};
use super::types::{DemoSource, DemoType, Game, GameMode, RankingFilter};

/// Typed parameter value bound to PostgreSQL placeholders (`$1`, `$2`, ...).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SqlParam {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    TextArray(Vec<String>),
    IntArray(Vec<i64>),
}

impl From<bool> for SqlParam {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}

impl From<i32> for SqlParam {
    fn from(v: i32) -> Self {
        Self::Int(i64::from(v))
    }
}

impl From<i64> for SqlParam {
    fn from(v: i64) -> Self {
        Self::Int(v)
    }
}

impl From<u32> for SqlParam {
    fn from(v: u32) -> Self {
        Self::Int(i64::from(v))
    }
}

impl From<f64> for SqlParam {
    fn from(v: f64) -> Self {
        Self::Float(v)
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

impl From<Vec<i64>> for SqlParam {
    fn from(v: Vec<i64>) -> Self {
        Self::IntArray(v)
    }
}

/// Built SQL statement paired with positional bound parameters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuiltQuery {
    pub sql: String,
    pub params: Vec<SqlParam>,
}

impl BuiltQuery {
    pub fn new(sql: impl Into<String>, params: Vec<SqlParam>) -> Self {
        Self {
            sql: sql.into(),
            params,
        }
    }

    pub fn simple(sql: impl Into<String>) -> Self {
        Self {
            sql: sql.into(),
            params: Vec::new(),
        }
    }
}

/// SQL join kind used in `SelectQueryBuilder`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinKind {
    Inner,
    Left,
}

impl JoinKind {
    pub const fn as_sql(self) -> &'static str {
        match self {
            Self::Inner => "INNER JOIN",
            Self::Left => "LEFT JOIN",
        }
    }
}

/// Shared parameter counter ensuring unique `$N` placeholders across CTEs and main queries.
#[derive(Debug, Default)]
pub struct ParamCollector {
    params: Vec<SqlParam>,
}

impl ParamCollector {
    pub fn new() -> Self {
        Self { params: Vec::new() }
    }

    pub fn push(&mut self, value: impl Into<SqlParam>) -> String {
        self.params.push(value.into());
        format!("${}", self.params.len())
    }

    pub fn push_list<T, F>(&mut self, values: &[T], convert: F) -> String
    where
        F: Fn(&T) -> SqlParam,
    {
        let placeholders: Vec<String> = values.iter().map(|v| self.push(convert(v))).collect();
        format!("({})", placeholders.join(", "))
    }

    pub fn into_params(self) -> Vec<SqlParam> {
        self.params
    }
}

/// Fluent builder for PostgreSQL `SELECT` queries (with optional `WITH` CTEs).
#[derive(Debug, Clone, Default)]
pub struct SelectQueryBuilder {
    ctes: Vec<(String, String)>,
    distinct: bool,
    distinct_on: Vec<String>,
    selects: Vec<String>,
    from: String,
    joins: Vec<(JoinKind, String, String)>,
    wheres: Vec<String>,
    group_by: Vec<String>,
    having: Vec<String>,
    order_by: Vec<String>,
    limit: Option<u64>,
    params: Vec<SqlParam>,
}

impl SelectQueryBuilder {
    pub fn new(from: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            ..Default::default()
        }
    }

    pub fn with_cte(mut self, name: impl Into<String>, subquery: BuiltQuery) -> Self {
        let offset = self.params.len();
        let rebased = rebase_placeholders(&subquery.sql, offset);
        self.params.extend(subquery.params);
        self.ctes.push((name.into(), rebased));
        self
    }

    pub fn distinct(mut self) -> Self {
        self.distinct = true;
        self
    }

    pub fn distinct_on(mut self, expr: impl Into<String>) -> Self {
        self.distinct_on.push(expr.into());
        self
    }

    pub fn select(mut self, expr: impl Into<String>) -> Self {
        self.selects.push(expr.into());
        self
    }

    pub fn select_many(mut self, exprs: &[&str]) -> Self {
        for expr in exprs {
            self.selects.push((*expr).to_owned());
        }
        self
    }

    pub fn inner_join(mut self, table: impl Into<String>, on: impl Into<String>) -> Self {
        self.joins.push((JoinKind::Inner, table.into(), on.into()));
        self
    }

    pub fn left_join(mut self, table: impl Into<String>, on: impl Into<String>) -> Self {
        self.joins.push((JoinKind::Left, table.into(), on.into()));
        self
    }

    pub fn where_raw(mut self, condition: impl Into<String>) -> Self {
        self.wheres.push(condition.into());
        self
    }

    pub fn where_eq(mut self, column: &str, value: impl Into<SqlParam>) -> Self {
        let ph = self.push_param(value);
        self.wheres.push(format!("{column} = {ph}"));
        self
    }

    pub fn where_ne(mut self, column: &str, value: impl Into<SqlParam>) -> Self {
        let ph = self.push_param(value);
        self.wheres.push(format!("{column} != {ph}"));
        self
    }

    pub fn where_gt(mut self, column: &str, value: impl Into<SqlParam>) -> Self {
        let ph = self.push_param(value);
        self.wheres.push(format!("{column} > {ph}"));
        self
    }

    pub fn where_gte(mut self, column: &str, value: impl Into<SqlParam>) -> Self {
        let ph = self.push_param(value);
        self.wheres.push(format!("{column} >= {ph}"));
        self
    }

    pub fn where_in_strings(mut self, column: &str, values: &[String]) -> Self {
        if values.is_empty() {
            self.wheres.push("1 = 0".to_owned());
            return self;
        }
        let phs: Vec<String> = values.iter().map(|v| self.push_param(v.clone())).collect();
        self.wheres.push(format!("{column} IN ({})", phs.join(", ")));
        self
    }

    pub fn where_not_in_strings(mut self, column: &str, values: &[String]) -> Self {
        if values.is_empty() {
            return self;
        }
        let phs: Vec<String> = values.iter().map(|v| self.push_param(v.clone())).collect();
        self.wheres.push(format!("{column} NOT IN ({})", phs.join(", ")));
        self
    }

    pub fn where_in_i64(mut self, column: &str, values: &[i64]) -> Self {
        if values.is_empty() {
            self.wheres.push("1 = 0".to_owned());
            return self;
        }
        let phs: Vec<String> = values.iter().map(|v| self.push_param(*v)).collect();
        self.wheres.push(format!("{column} IN ({})", phs.join(", ")));
        self
    }

    pub fn where_any_strings(mut self, column: &str, values: &[String]) -> Self {
        let ph = self.push_param(values.to_vec());
        self.wheres.push(format!("{column} = ANY({ph})"));
        self
    }

    pub fn where_between_dates(mut self, column: &str, start_date: &str, end_date: &str) -> Self {
        let start_ph = self.push_param(start_date.to_owned());
        let end_ph = self.push_param(end_date.to_owned());
        self.wheres
            .push(format!("{column} BETWEEN {start_ph} AND {end_ph}"));
        self
    }

    pub fn where_ilike(mut self, column: &str, pattern: &str) -> Self {
        let ph = self.push_param(pattern.to_owned());
        self.wheres.push(format!("{column} ILIKE {ph}"));
        self
    }

    pub fn where_subquery(mut self, prefix: &str, subquery: BuiltQuery, suffix: &str) -> Self {
        let offset = self.params.len();
        let rebased = rebase_placeholders(&subquery.sql, offset);
        self.params.extend(subquery.params);
        self.wheres.push(format!("{prefix}({rebased}){suffix}"));
        self
    }

    pub fn select_param_expr(mut self, template_with_ph: &str, value: impl Into<SqlParam>, alias: &str) -> Self {
        let ph = self.push_param(value);
        let expr = template_with_ph.replace("{p}", &ph);
        self.selects.push(format!("{expr} AS {alias}"));
        self
    }

    pub fn group_by(mut self, column: impl Into<String>) -> Self {
        self.group_by.push(column.into());
        self
    }

    pub fn group_by_many(mut self, columns: &[&str]) -> Self {
        for column in columns {
            self.group_by.push((*column).to_owned());
        }
        self
    }

    pub fn having_raw(mut self, condition: impl Into<String>) -> Self {
        self.having.push(condition.into());
        self
    }

    pub fn having_cmp(mut self, expr: &str, op: &str, value: impl Into<SqlParam>) -> Self {
        let ph = self.push_param(value);
        self.having.push(format!("{expr} {op} {ph}"));
        self
    }

    pub fn order_by(mut self, expr: impl Into<String>) -> Self {
        self.order_by.push(expr.into());
        self
    }

    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn push_param(&mut self, value: impl Into<SqlParam>) -> String {
        self.params.push(value.into());
        format!("${}", self.params.len())
    }

    pub fn build(self) -> BuiltQuery {
        let mut parts: Vec<String> = Vec::new();
        if !self.ctes.is_empty() {
            let cte_sql: Vec<String> = self
                .ctes
                .iter()
                .map(|(name, sql)| format!("{name} AS ({sql})"))
                .collect();
            parts.push(format!("WITH {}", cte_sql.join(", ")));
        }

        let mut select_kw = String::from("SELECT");
        if !self.distinct_on.is_empty() {
            select_kw.push_str(&format!(" DISTINCT ON ({})", self.distinct_on.join(", ")));
        } else if self.distinct {
            select_kw.push_str(" DISTINCT");
        }

        let projection = if self.selects.is_empty() {
            "*".to_owned()
        } else {
            self.selects.join(", ")
        };
        parts.push(format!("{select_kw} {projection} FROM {}", self.from));

        for (kind, table, on) in self.joins {
            parts.push(format!("{} {table} ON {on}", kind.as_sql()));
        }
        if !self.wheres.is_empty() {
            parts.push(format!("WHERE {}", self.wheres.join(" AND ")));
        }
        if !self.group_by.is_empty() {
            parts.push(format!("GROUP BY {}", self.group_by.join(", ")));
        }
        if !self.having.is_empty() {
            parts.push(format!("HAVING {}", self.having.join(" AND ")));
        }
        if !self.order_by.is_empty() {
            parts.push(format!("ORDER BY {}", self.order_by.join(", ")));
        }
        if let Some(limit) = self.limit {
            parts.push(format!("LIMIT {limit}"));
        }

        BuiltQuery::new(parts.join(" "), self.params)
    }
}

/// Rebases `$N` positional placeholders in a subquery by `offset` (skips string literals).
pub fn rebase_placeholders(sql: &str, offset: usize) -> String {
    if offset == 0 {
        return sql.to_owned();
    }
    let bytes = sql.as_bytes();
    let mut out = String::with_capacity(sql.len() + 8);
    let mut i = 0;
    let mut in_single_quote = false;
    while i < bytes.len() {
        let ch = bytes[i];
        if ch == b'\'' {
            in_single_quote = !in_single_quote;
            out.push('\'');
            i += 1;
            continue;
        }
        if !in_single_quote && ch == b'$' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_digit() {
                end += 1;
            }
            if end > start
                && let Ok(idx) = sql[start..end].parse::<usize>()
            {
                out.push('$');
                out.push_str(&(idx + offset).to_string());
                i = end;
                continue;
            }
        }
        out.push(ch as char);
        i += 1;
    }
    out
}

/// Reusable match filter criteria matching `node/database/match/apply-match-filters.ts`.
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

/// Applies `MatchFilters` onto a `SelectQueryBuilder` referencing `matches` and `demos`.
pub fn apply_match_filters(mut query: SelectQueryBuilder, filters: &MatchFilters) -> SelectQueryBuilder {
    if let (Some(start), Some(end)) = (&filters.start_date, &filters.end_date)
        && !start.is_empty()
        && !end.is_empty()
    {
        query = query.where_between_dates("demos.date", start, end);
    }

    if let Some(ranking) = filters.ranking
        && ranking != RankingFilter::All
    {
        query = query.where_eq("matches.is_ranked", ranking == RankingFilter::Ranked);
    }

    if !filters.demo_sources.is_empty() {
        let sources: Vec<String> = filters
            .demo_sources
            .iter()
            .map(|s| s.as_str().to_owned())
            .collect();
        query = query.where_in_strings("demos.source", &sources);
    }

    if !filters.games.is_empty() {
        let games: Vec<String> = filters.games.iter().map(|g| g.as_str().to_owned()).collect();
        query = query.where_in_strings("demos.game", &games);
    }

    if !filters.demo_types.is_empty() {
        let types: Vec<String> = filters
            .demo_types
            .iter()
            .map(|t| t.as_str().to_owned())
            .collect();
        query = query.where_in_strings("demos.type", &types);
    }

    if !filters.game_modes.is_empty() {
        let modes: Vec<String> = filters
            .game_modes
            .iter()
            .map(|m| m.as_str().to_owned())
            .collect();
        query = query.where_in_strings("matches.game_mode_str", &modes);
    }

    if !filters.max_rounds.is_empty() {
        let rounds: Vec<i64> = filters.max_rounds.iter().map(|r| i64::from(*r)).collect();
        query = query.where_in_i64("matches.max_rounds", &rounds);
    }

    if !filters.tag_ids.is_empty() {
        query = query
            .left_join("checksum_tags", "checksum_tags.checksum = matches.checksum")
            .where_in_strings("checksum_tags.tag_id", &filters.tag_ids);
    }

    query
}
