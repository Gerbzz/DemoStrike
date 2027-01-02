//! Pure-Rust logo registry descriptors ported from `ui/logos/**` (3 upstream files).

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/logos/faceit-logo.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/logos/renown-logo.tsx
// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/logos/valve-logo.tsx

use serde::{Deserialize, Serialize};

/// Identifiers for all brand logos ported in `ui/logos`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogoId {
    Faceit,
    Renown,
    Valve,
}

impl LogoId {
    pub const ALL: &'static [Self] = &[Self::Faceit, Self::Renown, Self::Valve];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Faceit => "faceit",
            Self::Renown => "renown",
            Self::Valve => "valve",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "faceit" => Some(Self::Faceit),
            "renown" => Some(Self::Renown),
            "valve" => Some(Self::Valve),
            _ => None,
        }
    }
}

/// Props shared by `FaceitLogo`, `RenownLogo`, and `ValveLogo`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogoProps {
    pub class_name: Option<String>,
}

/// SVG gradient stop descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct GradientStop {
    pub offset: Option<&'static str>,
    pub stop_color: &'static str,
    pub stop_opacity: Option<f64>,
}

/// SVG linear gradient definition descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LinearGradientDescriptor {
    pub id: &'static str,
    pub x1: &'static str,
    pub y1: &'static str,
    pub x2: &'static str,
    pub y2: &'static str,
    pub gradient_units: &'static str,
    pub gradient_transform: Option<&'static str>,
    pub stops: &'static [GradientStop],
}

/// Primitive SVG shape used inside a logo descriptor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum LogoShape {
    Path {
        id: Option<&'static str>,
        d: &'static str,
        fill: &'static str,
    },
    Polygon {
        id: Option<&'static str>,
        points: &'static str,
        fill: &'static str,
    },
}

/// Full declarative SVG descriptor for a logo component.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct LogoDescriptor {
    pub id: LogoId,
    pub component_name: &'static str,
    pub source_file: &'static str,
    pub xmlns: &'static str,
    pub view_box: &'static str,
    pub default_fill: Option<&'static str>,
    pub shapes: &'static [LogoShape],
    pub gradients: &'static [LinearGradientDescriptor],
}

const FACEIT_GRADIENT_STOPS: &[GradientStop] = &[
    GradientStop {
        offset: Some("0"),
        stop_color: "rgb(255,94,0)",
        stop_opacity: Some(1.0),
    },
    GradientStop {
        offset: Some("0.4"),
        stop_color: "rgb(255,106,11)",
        stop_opacity: Some(1.0),
    },
    GradientStop {
        offset: Some("0.5"),
        stop_color: "rgb(251,86,0)",
        stop_opacity: Some(1.0),
    },
    GradientStop {
        offset: Some("1"),
        stop_color: "rgb(255,105,0)",
        stop_opacity: Some(1.0),
    },
];

const FACEIT_GRADIENTS: &[LinearGradientDescriptor] = &[LinearGradientDescriptor {
    id: "gradient",
    x1: "0",
    y1: "0",
    x2: "1",
    y2: "0",
    gradient_units: "userSpaceOnUse",
    gradient_transform: Some("matrix(3.0219e-09,-67.308,-67.308,-3.0219e-09,42.5944,0.692)"),
    stops: FACEIT_GRADIENT_STOPS,
}];

const FACEIT_SHAPES: &[LogoShape] = &[LogoShape::Path {
    id: None,
    d: "M85.188,1.35C85.188,0.673 84.44,0.459 84.084,0.993C73.714,16.922 67.87,26.008 62.597,34.275L0.772,34.275C-0.011,34.275 -0.296,35.273 0.38,35.522C26.036,45.215 63.095,59.789 83.799,67.949C84.333,68.162 85.188,67.664 85.188,67.308L85.188,1.35Z",
    fill: "url(#gradient)",
}];

/// Descriptor for `FaceitLogo` (`src/ui/logos/faceit-logo.tsx`).
pub const FACEIT_LOGO: LogoDescriptor = LogoDescriptor {
    id: LogoId::Faceit,
    component_name: "FaceitLogo",
    source_file: "rust-candidate/upstream/cs-demo-manager/src/ui/logos/faceit-logo.tsx",
    xmlns: "http://www.w3.org/2000/svg",
    view_box: "0 0 86 68",
    default_fill: None,
    shapes: FACEIT_SHAPES,
    gradients: FACEIT_GRADIENTS,
};

const RENOWN_GRADIENT_STOPS: &[GradientStop] = &[
    GradientStop {
        offset: None,
        stop_color: "#FF94AB",
        stop_opacity: None,
    },
    GradientStop {
        offset: Some("1"),
        stop_color: "#FFA576",
        stop_opacity: None,
    },
];

const RENOWN_GRADIENTS: &[LinearGradientDescriptor] = &[LinearGradientDescriptor {
    id: "gradient",
    x1: "23.0615",
    y1: "0",
    x2: "33.7051",
    y2: "-7.00734e-10",
    gradient_units: "userSpaceOnUse",
    gradient_transform: None,
    stops: RENOWN_GRADIENT_STOPS,
}];

const RENOWN_SHAPES: &[LogoShape] = &[
    LogoShape::Path {
        id: Some("right"),
        d: "M61.578 12.3159H40.052L33.1569 20.5865H42.2382L35.3432 28.2932L42.2382 35.9998H55.5238L47.956 27.5413L61.578 12.3159Z",
        fill: "currentColor",
    },
    LogoShape::Path {
        id: Some("crown"),
        d: "M30.3164 17.9998L24.6322 11.6807L30.3164 0L36.0006 11.6807L30.3164 17.9998Z",
        fill: "url(#gradient)",
    },
    LogoShape::Path {
        id: Some("left"),
        d: "M8.7738e-05 12.3159H20.8085L27.4738 20.5865H18.6952L25.3604 28.2932L18.6952 35.9998H5.85247L13.1679 27.5413L8.7738e-05 12.3159Z",
        fill: "currentColor",
    },
];

/// Descriptor for `RenownLogo` (`src/ui/logos/renown-logo.tsx`).
pub const RENOWN_LOGO: LogoDescriptor = LogoDescriptor {
    id: LogoId::Renown,
    component_name: "RenownLogo",
    source_file: "rust-candidate/upstream/cs-demo-manager/src/ui/logos/renown-logo.tsx",
    xmlns: "http://www.w3.org/2000/svg",
    view_box: "0 0 62 36",
    default_fill: Some("none"),
    shapes: RENOWN_SHAPES,
    gradients: RENOWN_GRADIENTS,
};

const VALVE_SHAPES: &[LogoShape] = &[
    LogoShape::Polygon {
        id: None,
        points: "142.57 36.95 134.84 67.88 151.01 67.88 142.57 36.95",
        fill: "#f74843",
    },
    LogoShape::Path {
        id: None,
        d: "M47.1,24.6l14.1,55.3L75,24.6h15.2L67.9,97.8H54.5L32.7,24.6H47.1z M132.4,24.6h19.7l20.8,73.3h-14.8 l-4.9-18.3h-21.9c0,0-3.8,14.7-4.6,18c-4.4,0.3-15.1,0-15.1,0L132.4,24.6z M208.4,24.6h14.4v60.9h30.7v12.3h-45.1L208.4,24.6z M285.9,24.6L300,79.2l13.7-54.6h14.8l-22.2,73.3h-13l-22.2-73.3L285.9,24.6z M389.5,24.6v9.5h-19.7v10.6h18v9.5h-18v10.9h19.7 v9.5h-30.7v-50H389.5z M0,123.2h436V-1.1H0",
        fill: "#f74843",
    },
];

/// Descriptor for `ValveLogo` (`src/ui/logos/valve-logo.tsx`).
pub const VALVE_LOGO: LogoDescriptor = LogoDescriptor {
    id: LogoId::Valve,
    component_name: "ValveLogo",
    source_file: "rust-candidate/upstream/cs-demo-manager/src/ui/logos/valve-logo.tsx",
    xmlns: "http://www.w3.org/2000/svg",
    view_box: "0 0 436 121.06",
    default_fill: None,
    shapes: VALVE_SHAPES,
    gradients: &[],
};

/// Registry of all ported platform logos.
pub const ALL_LOGOS: &[LogoDescriptor] = &[FACEIT_LOGO, RENOWN_LOGO, VALVE_LOGO];

/// Retrieves a logo descriptor by typed `LogoId`.
pub const fn get_logo(id: LogoId) -> &'static LogoDescriptor {
    match id {
        LogoId::Faceit => &FACEIT_LOGO,
        LogoId::Renown => &RENOWN_LOGO,
        LogoId::Valve => &VALVE_LOGO,
    }
}

/// Retrieves a logo descriptor by case-insensitive platform name.
pub fn logo_by_name(name: &str) -> Option<&'static LogoDescriptor> {
    LogoId::from_name(name).map(get_logo)
}

/// Renders the exact SVG markup for a logo descriptor with optional CSS `class` attribute.
pub fn render_logo_svg(id: LogoId, props: &LogoProps) -> String {
    let logo = get_logo(id);
    let mut svg = String::new();
    svg.push_str("<svg xmlns=\"");
    svg.push_str(logo.xmlns);
    svg.push_str("\" viewBox=\"");
    svg.push_str(logo.view_box);
    svg.push('"');
    if let Some(fill) = logo.default_fill {
        svg.push_str(" fill=\"");
        svg.push_str(fill);
        svg.push('"');
    }
    if let Some(class_name) = props.class_name.as_deref() {
        svg.push_str(" class=\"");
        svg.push_str(class_name);
        svg.push('"');
    }
    svg.push('>');

    for shape in logo.shapes {
        match *shape {
            LogoShape::Path { id, d, fill } => {
                svg.push_str("<path");
                if let Some(shape_id) = id {
                    svg.push_str(" id=\"");
                    svg.push_str(shape_id);
                    svg.push('"');
                }
                svg.push_str(" d=\"");
                svg.push_str(d);
                svg.push_str("\" fill=\"");
                svg.push_str(fill);
                svg.push_str("\"/>");
            }
            LogoShape::Polygon { id, points, fill } => {
                svg.push_str("<polygon");
                if let Some(shape_id) = id {
                    svg.push_str(" id=\"");
                    svg.push_str(shape_id);
                    svg.push('"');
                }
                svg.push_str(" points=\"");
                svg.push_str(points);
                svg.push_str("\" fill=\"");
                svg.push_str(fill);
                svg.push_str("\"/>");
            }
        }
    }

    if !logo.gradients.is_empty() {
        svg.push_str("<defs>");
        for gradient in logo.gradients {
            svg.push_str("<linearGradient id=\"");
            svg.push_str(gradient.id);
            svg.push_str("\" x1=\"");
            svg.push_str(gradient.x1);
            svg.push_str("\" y1=\"");
            svg.push_str(gradient.y1);
            svg.push_str("\" x2=\"");
            svg.push_str(gradient.x2);
            svg.push_str("\" y2=\"");
            svg.push_str(gradient.y2);
            svg.push_str("\" gradientUnits=\"");
            svg.push_str(gradient.gradient_units);
            svg.push('"');
            if let Some(transform) = gradient.gradient_transform {
                svg.push_str(" gradientTransform=\"");
                svg.push_str(transform);
                svg.push('"');
            }
            svg.push('>');
            for stop in gradient.stops {
                svg.push_str("<stop");
                if let Some(offset) = stop.offset {
                    svg.push_str(" offset=\"");
                    svg.push_str(offset);
                    svg.push('"');
                }
                svg.push_str(" stop-color=\"");
                svg.push_str(stop.stop_color);
                svg.push('"');
                if let Some(opacity) = stop.stop_opacity {
                    svg.push_str(" stop-opacity=\"");
                    svg.push_str(&opacity.to_string());
                    svg.push('"');
                }
                svg.push_str("/>");
            }
            svg.push_str("</linearGradient>");
        }
        svg.push_str("</defs>");
    }

    svg.push_str("</svg>");
    svg
}
