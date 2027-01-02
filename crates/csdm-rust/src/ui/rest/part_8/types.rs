//! Shared pure-Rust SVG icon descriptors, props, and round-end domain types for `ui_rest_part_8`.
//!
//! Self-contained module using only `std`, `serde`, `serde_json`, `thiserror`, and `chrono`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use thiserror::Error;

/// Errors returned by icon registry lookup and rendering helpers.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum SvgIconError {
    /// No registered SVG icon matched the requested identifier or path.
    #[error("unknown icon identifier: {0}")]
    UnknownIcon(String),
}

/// Static key-value attribute on an SVG element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SvgAttribute {
    /// Standard SVG attribute name (e.g. `"fill"`, `"stroke-linecap"`, `"viewBox"`).
    pub name: &'static str,
    /// Exact attribute value.
    pub value: &'static str,
}

impl SvgAttribute {
    /// Creates a new static SVG attribute pair.
    pub const fn new(name: &'static str, value: &'static str) -> Self {
        Self { name, value }
    }
}

/// Static SVG element node inside an icon descriptor tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SvgNode {
    /// SVG element tag name (e.g. `"path"`, `"g"`, `"circle"`, `"linearGradient"`).
    pub tag: &'static str,
    /// Static element attributes in source order.
    pub attrs: &'static [SvgAttribute],
    /// Nested child SVG elements.
    pub children: &'static [SvgNode],
}

impl SvgNode {
    /// Recursively counts this element and all descendants.
    pub const fn element_count(&self) -> usize {
        let mut count = 1;
        let mut i = 0;
        while i < self.children.len() {
            count += self.children[i].element_count();
            i += 1;
        }
        count
    }

    /// Recursively counts `<path>` elements in this subtree.
    pub fn path_count(&self) -> usize {
        let self_count = usize::from(self.tag == "path");
        self_count + self.children.iter().map(SvgNode::path_count).sum::<usize>()
    }

    /// Writes this node and its descendants as valid SVG markup.
    pub fn write_svg(&self, out: &mut String) {
        out.push('<');
        out.push_str(self.tag);
        for attr in self.attrs {
            out.push(' ');
            out.push_str(attr.name);
            out.push_str("=\"");
            push_xml_escaped(out, attr.value);
            out.push('"');
        }
        if self.children.is_empty() {
            out.push_str(" />");
        } else {
            out.push('>');
            for child in self.children {
                child.write_svg(out);
            }
            out.push_str("</");
            out.push_str(self.tag);
            out.push('>');
        }
    }

    /// Serializes this node tree into a JSON descriptor value.
    pub fn to_json(&self) -> serde_json::Value {
        let mut attrs = serde_json::Map::new();
        for attr in self.attrs {
            attrs.insert(
                attr.name.to_owned(),
                serde_json::Value::String(attr.value.to_owned()),
            );
        }
        let children: Vec<serde_json::Value> = self.children.iter().map(SvgNode::to_json).collect();
        serde_json::json!({
            "tag": self.tag,
            "attrs": attrs,
            "children": children,
        })
    }
}

/// Optional runtime props applied when rendering an SVG icon.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SvgProps {
    /// Optional square pixel size prop used by icons that expose `size?: number`.
    pub size: Option<u32>,
    /// Optional explicit `width` attribute override.
    pub width: Option<String>,
    /// Optional explicit `height` attribute override.
    pub height: Option<String>,
    /// Optional `color` attribute override.
    pub color: Option<String>,
    /// Optional `fill` attribute override.
    pub fill: Option<String>,
    /// Optional `stroke` attribute override.
    pub stroke: Option<String>,
    /// Optional CSS `class` attribute (React `className`).
    pub class_name: Option<String>,
    /// Optional accessible `<title>` element text.
    pub title: Option<String>,
    /// Additional spread SVG attributes in deterministic key order.
    #[serde(default)]
    pub extra_attrs: BTreeMap<String, String>,
}

impl SvgProps {
    /// Convenience builder setting the `size` prop (for icons accepting `size?: number`).
    pub fn with_size(size: u32) -> Self {
        Self {
            size: Some(size),
            ..Self::default()
        }
    }

    /// Convenience builder setting CSS `class` (`className`).
    pub fn with_class(class_name: impl Into<String>) -> Self {
        Self {
            class_name: Some(class_name.into()),
            ..Self::default()
        }
    }
}

/// Classification for ported icon modules under `ui/icons/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IconCategory {
    /// Standalone icon under `ui/icons/*.tsx`.
    General,
    /// Weapon silhouette icon under `ui/icons/weapons/*.tsx`.
    Weapon,
    /// Composite React wrapper component dispatching to other icons.
    Composite,
}

/// Complete pure-Rust descriptor for a ported SVG icon component.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IconDescriptor {
    /// Canonical relative icon slug (e.g. `"airborne-kill-icon"`, `"weapons/ak47-icon"`).
    pub name: &'static str,
    /// Exact exported TypeScript component name (e.g. `"AirborneKillIcon"`, `"AK47Icon"`).
    pub component_name: &'static str,
    /// Exact upstream manifest path for this icon.
    pub source_path: &'static str,
    /// Icon category (`General` or `Weapon`).
    pub category: IconCategory,
    /// Exact `viewBox` attribute string.
    pub view_box: &'static str,
    /// All static attributes on the root `<svg>` element except `ref` and `{...props}`.
    pub svg_attrs: &'static [SvgAttribute],
    /// Direct child SVG elements inside `<svg>...</svg>`.
    pub nodes: &'static [SvgNode],
    /// Whether the upstream component declares `size?: number` mapped to `width`/`height`.
    pub accepts_size_prop: bool,
    /// Whether the upstream component declares `ref?: React.Ref<SVGSVGElement>`.
    pub accepts_ref_prop: bool,
    /// Whether the upstream component spreads `{...props}` onto `<svg>`.
    pub accepts_spread_props: bool,
}

impl IconDescriptor {
    /// Returns the total count of nested SVG elements inside this icon.
    pub fn element_count(&self) -> usize {
        self.nodes.iter().map(SvgNode::element_count).sum()
    }

    /// Returns the total count of `<path>` elements inside this icon.
    pub fn path_count(&self) -> usize {
        self.nodes.iter().map(SvgNode::path_count).sum()
    }

    /// Renders this icon into an SVG string, applying `props` faithfully to the upstream contract.
    pub fn render_svg(&self, props: &SvgProps) -> String {
        let mut attrs: Vec<(String, String)> = Vec::with_capacity(self.svg_attrs.len() + 8);
        for attr in self.svg_attrs {
            attrs.push((attr.name.to_owned(), attr.value.to_owned()));
        }

        if self.accepts_size_prop
            && let Some(size) = props.size
        {
            let size_str = size.to_string();
            upsert_attr(&mut attrs, "width", size_str.clone());
            upsert_attr(&mut attrs, "height", size_str);
        }

        if self.accepts_spread_props {
            if let Some(ref width) = props.width {
                upsert_attr(&mut attrs, "width", width.clone());
            }
            if let Some(ref height) = props.height {
                upsert_attr(&mut attrs, "height", height.clone());
            }
            if let Some(ref color) = props.color {
                upsert_attr(&mut attrs, "color", color.clone());
            }
            if let Some(ref fill) = props.fill {
                upsert_attr(&mut attrs, "fill", fill.clone());
            }
            if let Some(ref stroke) = props.stroke {
                upsert_attr(&mut attrs, "stroke", stroke.clone());
            }
            if let Some(ref class_name) = props.class_name {
                upsert_attr(&mut attrs, "class", class_name.clone());
            }
            for (key, value) in &props.extra_attrs {
                upsert_attr(&mut attrs, key, value.clone());
            }
        }

        let mut out = String::with_capacity(256);
        out.push_str("<svg");
        for (name, value) in attrs {
            out.push(' ');
            out.push_str(&name);
            out.push_str("=\"");
            push_xml_escaped(&mut out, &value);
            out.push('"');
        }
        out.push('>');

        if let Some(ref title) = props.title {
            out.push_str("<title>");
            push_xml_escaped(&mut out, title);
            out.push_str("</title>");
        }

        for node in self.nodes {
            node.write_svg(&mut out);
        }
        out.push_str("</svg>");
        out
    }

    /// Serializes this icon descriptor and its geometry tree to `serde_json::Value`.
    pub fn to_descriptor_json(&self) -> serde_json::Value {
        let mut svg_attrs = serde_json::Map::new();
        for attr in self.svg_attrs {
            svg_attrs.insert(
                attr.name.to_owned(),
                serde_json::Value::String(attr.value.to_owned()),
            );
        }
        let nodes: Vec<serde_json::Value> = self.nodes.iter().map(SvgNode::to_json).collect();
        serde_json::json!({
            "name": self.name,
            "component_name": self.component_name,
            "source_path": self.source_path,
            "category": self.category,
            "view_box": self.view_box,
            "svg_attrs": svg_attrs,
            "element_count": self.element_count(),
            "path_count": self.path_count(),
            "accepts_size_prop": self.accepts_size_prop,
            "accepts_ref_prop": self.accepts_ref_prop,
            "accepts_spread_props": self.accepts_spread_props,
            "nodes": nodes,
        })
    }
}

/// Descriptor for a composite icon wrapper component (e.g. `RoundEndReasonIcon`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompositeIconDescriptor {
    /// Canonical relative slug (e.g. `"round-end-reason-icon"`).
    pub name: &'static str,
    /// Exact exported TypeScript component name.
    pub component_name: &'static str,
    /// Exact upstream manifest path.
    pub source_path: &'static str,
    /// Component category (`IconCategory::Composite`).
    pub category: IconCategory,
    /// Child icon slugs referenced by the composite component.
    pub delegated_icons: &'static [&'static str],
}

/// Snapshot metadata emitted by `registry_snapshot`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IconRegistrySnapshot {
    /// Total SVG icon descriptors registered.
    pub svg_icon_count: usize,
    /// Total general icons registered.
    pub general_icon_count: usize,
    /// Total weapon icons registered.
    pub weapon_icon_count: usize,
    /// Total composite components registered.
    pub composite_count: usize,
    /// Total upstream source files covered by this shard.
    pub total_source_files: usize,
    /// Timestamp when the snapshot was constructed.
    pub generated_at: DateTime<Utc>,
}

/// Mirror of `@akiver/cs-demo-analyzer` `RoundEndReason` numeric discriminants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum RoundEndReason {
    StillInProgress = 0,
    TargetBombed = 1,
    VipEscaped = 2,
    VipKilled = 3,
    TerroristsEscaped = 4,
    CounterTerroristsStoppedEscape = 5,
    TerroristsStopped = 6,
    BombDefused = 7,
    CtWin = 8,
    TerroristWin = 9,
    Draw = 10,
    HostagesRescued = 11,
    TargetSaved = 12,
    HostagesNotRescued = 13,
    TerroristsNotEscaped = 14,
    VipNotEscaped = 15,
    GameStart = 16,
    TerroristsSurrender = 17,
    CounterTerroristsSurrender = 18,
    TerroristsPlanted = 19,
    CounterTerroristsReachedHostage = 20,
}

impl RoundEndReason {
    /// All 21 upstream `RoundEndReason` variants in discriminant order.
    pub const ALL: &'static [Self] = &[
        Self::StillInProgress,
        Self::TargetBombed,
        Self::VipEscaped,
        Self::VipKilled,
        Self::TerroristsEscaped,
        Self::CounterTerroristsStoppedEscape,
        Self::TerroristsStopped,
        Self::BombDefused,
        Self::CtWin,
        Self::TerroristWin,
        Self::Draw,
        Self::HostagesRescued,
        Self::TargetSaved,
        Self::HostagesNotRescued,
        Self::TerroristsNotEscaped,
        Self::VipNotEscaped,
        Self::GameStart,
        Self::TerroristsSurrender,
        Self::CounterTerroristsSurrender,
        Self::TerroristsPlanted,
        Self::CounterTerroristsReachedHostage,
    ];
}

/// Mirror of `@akiver/cs-demo-analyzer` `TeamNumber` numeric discriminants.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum TeamNumber {
    Unassigned = 0,
    Spectator = 1,
    T = 2,
    #[serde(rename = "CT")]
    Ct = 3,
}

/// Ported helper matching `src/ui/styles/get-team-color.ts`.
pub const fn get_team_color(team_number: TeamNumber) -> &'static str {
    match team_number {
        TeamNumber::Ct => "#378ef0",
        _ => "#f29423",
    }
}

/// Minimal round projection required by `RoundEndReasonIcon`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundIconInput {
    /// How the round ended (`round.endReason`).
    pub end_reason: RoundEndReason,
    /// Side that won the round (`round.winnerSide`).
    pub winner_side: TeamNumber,
}

/// Rendered representation of `RoundEndReasonIcon`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoundEndReasonIconRender {
    /// Wrapper CSS class (`"w-20"`).
    pub wrapper_class: &'static str,
    /// Inline CSS color value resolved from `get_team_color(round.winner_side)`.
    pub color: &'static str,
    /// Selected child icon descriptor, or `None` when the upstream switch returns `null`.
    pub icon: Option<&'static IconDescriptor>,
}

impl RoundEndReasonIconRender {
    /// Serializes the rendered wrapper `<div>` and optional inner `<svg>` markup.
    pub fn to_html_snippet(&self) -> String {
        let mut out = String::new();
        let _ = write!(
            out,
            "<div class=\"{}\" style=\"color: {};\">",
            self.wrapper_class, self.color
        );
        if let Some(icon) = self.icon {
            out.push_str(&icon.render_svg(&SvgProps::default()));
        }
        out.push_str("</div>");
        out
    }
}

fn upsert_attr(attrs: &mut Vec<(String, String)>, name: &str, value: String) {
    if let Some((_, existing)) = attrs.iter_mut().find(|(key, _)| key == name) {
        *existing = value;
    } else {
        attrs.push((name.to_owned(), value));
    }
}

fn push_xml_escaped(out: &mut String, text: &str) {
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
}
