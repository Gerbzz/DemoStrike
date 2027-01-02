//! General UI icons batch A (33 icons).
//!
//! Auto-ported faithfully from upstream CS Demo Manager SVG icon TSX modules.

use super::types::{IconCategory, IconDescriptor, SvgAttribute, SvgNode};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/airborne-kill-icon.tsx
pub const AIRBORNE_KILL_ICON: IconDescriptor = IconDescriptor {
    name: "airborne-kill-icon",
    component_name: "AirborneKillIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/airborne-kill-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 32.074 32.074",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 32.074 32.074"),
        SvgAttribute::new("enable-background", "new 0 0 32.074 32.074"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "currentColor"),
                SvgAttribute::new("stroke", "#000"),
                SvgAttribute::new("stroke-linecap", "round"),
                SvgAttribute::new("d", "M27.009,28.318\n\t\t\tc0.593-0.221,0.552-0.617-0.116-1.191c-1.334-1.139-1.866-2.197-1.596-3.182c0.132-0.486,0.598-1.117,1.397-1.893\n\t\t\tc0.466-0.449,1.249-1.172,2.354-2.166c0.938-0.922,1.599-1.76,1.972-2.514c0.492-0.982,0.583-1.945,0.272-2.889\n\t\t\tc-0.56-1.712-2.405-2.707-5.535-2.982c-0.848-0.078-2.233-0.124-4.157-0.135c-1.821-0.015-3.148-0.068-3.979-0.16\n\t\t\tc-2.416-0.272-4.836-0.894-7.258-1.867C7.938,8.367,6.071,7.325,4.763,6.212C3.452,5.1,2.067,3.536,0.61,1.521\n\t\t\tc-0.185,5.724,2.195,9.879,7.139,12.468c-2.309,0.238-4.547-0.446-6.719-2.053c1.658,4.485,5.049,6.988,10.169,7.512\n\t\t\tc-1.405,1.018-3.315,1.168-5.726,0.449c2.223,2.84,6.178,4.176,11.864,4.004c-1.101,0.969-2.47,1.529-4.104,1.678\n\t\t\tc2.391,1.627,5.613,2.031,9.664,1.215C24.326,27.83,25.695,28.34,27.009,28.318z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: true,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/armor-icon.tsx
pub const ARMOR_ICON: IconDescriptor = IconDescriptor {
    name: "armor-icon",
    component_name: "ArmorIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/armor-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 32 32",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 32 32"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#fff"),
                SvgAttribute::new("stroke", "#000"),
                SvgAttribute::new("d", "M15.9,31.2c-1.3,0-6.1-1.7-9-4.5c-2.8-2.7-4.4-6-4.4-9.2V1.7c1-0.3,4.3-0.9,13.4-0.9c8.3,0,12.1,0.6,13.4,0.9v15.8c0,3-1.7,6.4-4.6,9.2C21.8,29.5,17.3,31.2,15.9,31.2z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: true,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/armor-with-helmet-icon.tsx
pub const ARMOR_WITH_HELMET_ICON: IconDescriptor = IconDescriptor {
    name: "armor-with-helmet-icon",
    component_name: "ArmorWithHelmetIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/armor-with-helmet-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 32 32",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 32 32"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#fff"),
                SvgAttribute::new("stroke", "none"),
                SvgAttribute::new("d", "M15.867,31.216c-1.329,0-6.119-1.7-9.033-4.499c-2.785-2.678-4.383-6.044-4.383-9.235V1.711c1.008-0.265,4.296-0.866,13.416-0.866c8.261,0,12.122,0.64,13.414,0.919v15.778c0,2.992-1.717,6.421-4.593,9.174C21.771,29.508,17.319,31.216,15.867,31.216z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#000"),
                SvgAttribute::new("stroke", "none"),
                SvgAttribute::new("d", "M24.76,19.83c-0.104,0-0.231-0.009-0.375-0.019c-0.113-0.008-0.234-0.016-0.362-0.022c-0.003-0.03-0.006-0.057-0.007-0.072c-0.032-0.406-0.032-0.577-0.032-1.122c0-0.082-0.026-0.817-0.938-1.344l-0.104-0.062c-0.73-0.435-1.558-0.928-6.916-0.928c-5.826,0-6.755,0.715-7.254,1.1c-0.495,0.38-1.058,0.813-1.058,1.411v1.04C7.615,19.82,7.468,19.83,7.313,19.83c-0.093,0-0.189-0.003-0.276-0.015c-0.093-0.047-0.419-0.513-0.419-1.539c0-1.1,0.113-1.383,0.362-2.002l0.097-0.243c0.121-0.31,0.265-0.586,0.402-0.854c0.224-0.435,0.455-0.884,0.576-1.416c0.172-0.756,1.004-3.138,1.942-4.269c1.35-1.632,3.32-2.425,6.026-2.425c3.521,0,4.577,1.116,5.801,2.408l0.073,0.078c0.542,0.572,1.313,1.815,1.912,4.496c0.155,0.7,0.374,1.111,0.606,1.545c0.122,0.228,0.251,0.469,0.379,0.776c0.246,0.599,0.284,1.036,0.317,1.961c0.021,0.627-0.071,1.105-0.157,1.324c-0.049,0.122-0.084,0.162-0.091,0.169C24.865,19.826,24.825,19.83,24.76,19.83z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#000"),
                SvgAttribute::new("stroke", "none"),
                SvgAttribute::new("d", "M16.024,7.599c3.292,0,4.183,0.94,5.415,2.242l0.074,0.078c0.405,0.428,1.176,1.549,1.784,4.273c0.165,0.743,0.412,1.206,0.65,1.653c0.124,0.232,0.241,0.452,0.354,0.724c0.216,0.525,0.248,0.905,0.28,1.778c0.013,0.392-0.023,0.699-0.063,0.898c-0.005-0.166-0.005-0.347-0.005-0.65c0-0.185-0.058-1.143-1.203-1.804l-0.1-0.059c-0.953-0.568-2.089-1.003-7.188-1.003c-5.543,0-6.818,0.625-7.577,1.209c-0.563,0.433-1.266,0.972-1.266,1.833c-0.02-0.14-0.032-0.304-0.032-0.495c0-0.998,0.088-1.217,0.324-1.805l0.099-0.248c0.108-0.276,0.24-0.532,0.38-0.803c0.238-0.464,0.485-0.944,0.621-1.54c0.159-0.699,0.965-3.002,1.835-4.05C11.649,8.329,13.486,7.599,16.024,7.599 M16.024,6.537c-3.678,0-5.479,1.461-6.436,2.617c-1.026,1.237-1.874,3.712-2.052,4.49c-0.177,0.779-0.636,1.379-0.954,2.193c-0.319,0.813-0.496,1.097-0.496,2.439c0,1.344,0.496,2.016,0.884,2.066c0.108,0.014,0.228,0.019,0.344,0.019c0.301,0,0.578-0.033,0.578-0.033s0.036,0.015,0.085,0.015c0.104,0,0.267-0.065,0.267-0.474c0-0.602,0-0.777,0-1.097c0-0.318,0.39-0.636,0.851-0.99c0.459-0.354,1.413-0.989,6.93-0.989s6.083,0.53,6.755,0.919c0.673,0.389,0.673,0.884,0.673,0.884c0,0.565,0,0.743,0.034,1.167c0.019,0.215,0.056,0.542,0.362,0.551c0.361,0.01,0.687,0.047,0.911,0.047c0.31,0,0.517-0.072,0.69-0.511c0.121-0.308,0.217-0.866,0.194-1.538c-0.033-0.912-0.07-1.444-0.358-2.146c-0.366-0.878-0.739-1.25-0.951-2.204c-0.141-0.629-0.743-3.395-2.051-4.774C20.978,7.81,19.846,6.537,16.024,6.537L16.024,6.537z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#000"),
                SvgAttribute::new("stroke", "none"),
                SvgAttribute::new("d", "M15.867,1.845c6.904,0,10.68,0.45,12.414,0.745v14.953c0,2.725-1.602,5.884-4.284,8.452c-2.745,2.627-6.994,4.222-8.13,4.222c-0.952,0-5.554-1.543-8.34-4.22c-2.591-2.49-4.076-5.594-4.076-8.514V2.522C4.955,2.249,8.434,1.845,15.867,1.845 M15.867,0.095c-12.209,0-14.166,1.083-14.166,1.083s0,10.77,0,16.305c0,3.664,1.92,7.187,4.613,9.776c3.059,2.938,8.063,4.708,9.553,4.708c1.668,0,6.303-1.801,9.34-4.708c2.752-2.634,4.824-6.199,4.824-9.716c0-7.401,0-16.365,0-16.365S26.712,0.095,15.867,0.095L15.867,0.095z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: true,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/arrow-down-long-icon.tsx
pub const ARROW_DOWN_LONG_ICON: IconDescriptor = IconDescriptor {
    name: "arrow-down-long-icon",
    component_name: "ArrowDownLongIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/arrow-down-long-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 320 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 320 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M9.375 329.4c12.51-12.51 32.76-12.49 45.25 0L128 402.8V32c0-17.69 14.31-32 32-32s32 14.31 32 32v370.8l73.38-73.38c12.5-12.5 32.75-12.5 45.25 0s12.5 32.75 0 45.25l-128 128c-12.5 12.5-32.75 12.5-45.25 0l-128-128C-3.125 362.1-3.125 341.9 9.375 329.4z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/arrow-up-long-icon.tsx
pub const ARROW_UP_LONG_ICON: IconDescriptor = IconDescriptor {
    name: "arrow-up-long-icon",
    component_name: "ArrowUpLongIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/arrow-up-long-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 320 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 320 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M310.6 182.6c-12.51 12.51-32.76 12.49-45.25 0L192 109.3V480c0 17.69-14.31 32-32 32s-32-14.31-32-32V109.3L54.63 182.6c-12.5 12.5-32.75 12.5-45.25 0s-12.5-32.75 0-45.25l128-128c12.5-12.5 32.75-12.5 45.25 0l128 128C323.1 149.9 323.1 170.1 310.6 182.6z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/bars-icon.tsx
pub const BARS_ICON: IconDescriptor = IconDescriptor {
    name: "bars-icon",
    component_name: "BarsIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/bars-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 448 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 448 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M16 132h416c8.837 0 16-7.163 16-16V76c0-8.837-7.163-16-16-16H16C7.163 60 0 67.163 0 76v40c0 8.837 7.163 16 16 16zm0 160h416c8.837 0 16-7.163 16-16v-40c0-8.837-7.163-16-16-16H16c-8.837 0-16 7.163-16 16v40c0 8.837 7.163 16 16 16zm0 160h416c8.837 0 16-7.163 16-16v-40c0-8.837-7.163-16-16-16H16c-8.837 0-16 7.163-16 16v40c0 8.837 7.163 16 16 16z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/blind-icon.tsx
pub const BLIND_ICON: IconDescriptor = IconDescriptor {
    name: "blind-icon",
    component_name: "BlindIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/blind-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 32.074 32.074",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 32.074 32.074"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M24.653 20.562c3.162-2.137 4.701-4.76 4.701-4.76s-4.11-7.656-13.544-7.656a14.48 14.48 0 0 0-3.208.358l2.968 2.973a4.244 4.244 0 0 1 4.497 4.54l1.686 1.681a6.228 6.228 0 0 0-2.315-7.081c4.001 1.063 6.428 3.69 7.502 5.141a15.28 15.28 0 0 1-3.697 3.333l1.41 1.471zm-8.964-.619a4.246 4.246 0 0 1-4.091-4.236l-1.776-1.659a6.22 6.22 0 0 0 2.286 6.652c-3.536-1.093-6.071-3.513-7.314-4.927a17.818 17.818 0 0 1 3.537-3.207l-1.43-1.46c-3.027 2.154-4.637 4.695-4.637 4.695s4.986 7.467 13.544 7.467c1.061 0 2.059-.1 2.992-.277.002 0-3.061-3.046-3.111-3.048zM2.75 5.478l2.706-2.706 23.172 23.165-2.706 2.706z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: true,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/calendar-icon.tsx
pub const CALENDAR_ICON: IconDescriptor = IconDescriptor {
    name: "calendar-icon",
    component_name: "CalendarIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/calendar-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 448 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 448 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M0 464c0 26.5 21.5 48 48 48h352c26.5 0 48-21.5 48-48V192H0v272zm320-196c0-6.6 5.4-12 12-12h40c6.6 0 12 5.4 12 12v40c0 6.6-5.4 12-12 12h-40c-6.6 0-12-5.4-12-12v-40zm0 128c0-6.6 5.4-12 12-12h40c6.6 0 12 5.4 12 12v40c0 6.6-5.4 12-12 12h-40c-6.6 0-12-5.4-12-12v-40zM192 268c0-6.6 5.4-12 12-12h40c6.6 0 12 5.4 12 12v40c0 6.6-5.4 12-12 12h-40c-6.6 0-12-5.4-12-12v-40zm0 128c0-6.6 5.4-12 12-12h40c6.6 0 12 5.4 12 12v40c0 6.6-5.4 12-12 12h-40c-6.6 0-12-5.4-12-12v-40zM64 268c0-6.6 5.4-12 12-12h40c6.6 0 12 5.4 12 12v40c0 6.6-5.4 12-12 12H76c-6.6 0-12-5.4-12-12v-40zm0 128c0-6.6 5.4-12 12-12h40c6.6 0 12 5.4 12 12v40c0 6.6-5.4 12-12 12H76c-6.6 0-12-5.4-12-12v-40zM400 64h-48V16c0-8.8-7.2-16-16-16h-32c-8.8 0-16 7.2-16 16v48H160V16c0-8.8-7.2-16-16-16h-32c-8.8 0-16 7.2-16 16v48H48C21.5 64 0 85.5 0 112v48h448v-48c0-26.5-21.5-48-48-48z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/check-circle-icon.tsx
pub const CHECK_CIRCLE_ICON: IconDescriptor = IconDescriptor {
    name: "check-circle-icon",
    component_name: "CheckCircleIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/check-circle-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 512 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 512 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M256 8C119.033 8 8 119.033 8 256s111.033 248 248 248 248-111.033 248-248S392.967 8 256 8zm0 48c110.532 0 200 89.451 200 200 0 110.532-89.451 200-200 200-110.532 0-200-89.451-200-200 0-110.532 89.451-200 200-200m140.204 130.267l-22.536-22.718c-4.667-4.705-12.265-4.736-16.97-.068L215.346 303.697l-59.792-60.277c-4.667-4.705-12.265-4.736-16.97-.069l-22.719 22.536c-4.705 4.667-4.736 12.265-.068 16.971l90.781 91.516c4.667 4.705 12.265 4.736 16.97.068l172.589-171.204c4.704-4.668 4.734-12.266.067-16.971z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: true,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/check-icon.tsx
pub const CHECK_ICON: IconDescriptor = IconDescriptor {
    name: "check-icon",
    component_name: "CheckIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/check-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 10 10",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 10 10"),
        SvgAttribute::new("fill", "currentcolor"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M9.1603 1.12218C9.50684 1.34873 9.60427 1.81354 9.37792 2.16038L5.13603 8.66012C5.01614 8.8438 4.82192 8.96576 4.60451 8.99384C4.3871 9.02194 4.1683 8.95335 4.00574 8.80615L1.24664 6.30769C0.939709 6.02975 0.916013 5.55541 1.19372 5.24822C1.47142 4.94102 1.94536 4.91731 2.2523 5.19524L4.36085 7.10461L8.12299 1.33999C8.34934 0.993152 8.81376 0.895638 9.1603 1.12218Z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: true,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/chevron-down-icon.tsx
pub const CHEVRON_DOWN_ICON: IconDescriptor = IconDescriptor {
    name: "chevron-down-icon",
    component_name: "ChevronDownIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/chevron-down-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 24 24",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 24 24"),
        SvgAttribute::new("fill", "none"),
        SvgAttribute::new("stroke", "currentColor"),
        SvgAttribute::new("stroke-width", "2"),
        SvgAttribute::new("stroke-linecap", "round"),
        SvgAttribute::new("stroke-linejoin", "round"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M6 9l6 6 6-6"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/clock-icon.tsx
pub const CLOCK_ICON: IconDescriptor = IconDescriptor {
    name: "clock-icon",
    component_name: "ClockIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/clock-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 96 96",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 96 96"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M48,4C23.7,4,4,23.7,4,48c0,24.301,19.7,44,44,44c24.301,0,44-19.699,44-44C92,23.7,72.301,4,48,4z M48,84  c-19.882,0-36-16.118-36-36s16.118-36,36-36s36,16.118,36,36S67.882,84,48,84z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M52,46.343V24c0-2.209-1.791-4-4-4s-4,1.791-4,4v24c0,0.009,0.003,0.018,0.003,0.027c0.001,0.253,0.026,0.506,0.076,0.755  c0.024,0.123,0.069,0.234,0.104,0.354c0.039,0.132,0.069,0.266,0.122,0.395c0.058,0.138,0.136,0.264,0.208,0.394  c0.054,0.1,0.097,0.2,0.16,0.295c0.147,0.221,0.314,0.428,0.501,0.613l11.311,11.312c1.562,1.562,4.097,1.562,5.658,0  c1.562-1.562,1.562-4.097,0-5.656L52,46.343z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/cogs-icon.tsx
pub const COGS_ICON: IconDescriptor = IconDescriptor {
    name: "cogs-icon",
    component_name: "CogsIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/cogs-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 640 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 640 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M512.1 191l-8.2 14.3c-3 5.3-9.4 7.5-15.1 5.4-11.8-4.4-22.6-10.7-32.1-18.6-4.6-3.8-5.8-10.5-2.8-15.7l8.2-14.3c-6.9-8-12.3-17.3-15.9-27.4h-16.5c-6 0-11.2-4.3-12.2-10.3-2-12-2.1-24.6 0-37.1 1-6 6.2-10.4 12.2-10.4h16.5c3.6-10.1 9-19.4 15.9-27.4l-8.2-14.3c-3-5.2-1.9-11.9 2.8-15.7 9.5-7.9 20.4-14.2 32.1-18.6 5.7-2.1 12.1.1 15.1 5.4l8.2 14.3c10.5-1.9 21.2-1.9 31.7 0L552 6.3c3-5.3 9.4-7.5 15.1-5.4 11.8 4.4 22.6 10.7 32.1 18.6 4.6 3.8 5.8 10.5 2.8 15.7l-8.2 14.3c6.9 8 12.3 17.3 15.9 27.4h16.5c6 0 11.2 4.3 12.2 10.3 2 12 2.1 24.6 0 37.1-1 6-6.2 10.4-12.2 10.4h-16.5c-3.6 10.1-9 19.4-15.9 27.4l8.2 14.3c3 5.2 1.9 11.9-2.8 15.7-9.5 7.9-20.4 14.2-32.1 18.6-5.7 2.1-12.1-.1-15.1-5.4l-8.2-14.3c-10.4 1.9-21.2 1.9-31.7 0zm-10.5-58.8c38.5 29.6 82.4-14.3 52.8-52.8-38.5-29.7-82.4 14.3-52.8 52.8zM386.3 286.1l33.7 16.8c10.1 5.8 14.5 18.1 10.5 29.1-8.9 24.2-26.4 46.4-42.6 65.8-7.4 8.9-20.2 11.1-30.3 5.3l-29.1-16.8c-16 13.7-34.6 24.6-54.9 31.7v33.6c0 11.6-8.3 21.6-19.7 23.6-24.6 4.2-50.4 4.4-75.9 0-11.5-2-20-11.9-20-23.6V418c-20.3-7.2-38.9-18-54.9-31.7L74 403c-10 5.8-22.9 3.6-30.3-5.3-16.2-19.4-33.3-41.6-42.2-65.7-4-10.9.4-23.2 10.5-29.1l33.3-16.8c-3.9-20.9-3.9-42.4 0-63.4L12 205.8c-10.1-5.8-14.6-18.1-10.5-29 8.9-24.2 26-46.4 42.2-65.8 7.4-8.9 20.2-11.1 30.3-5.3l29.1 16.8c16-13.7 34.6-24.6 54.9-31.7V57.1c0-11.5 8.2-21.5 19.6-23.5 24.6-4.2 50.5-4.4 76-.1 11.5 2 20 11.9 20 23.6v33.6c20.3 7.2 38.9 18 54.9 31.7l29.1-16.8c10-5.8 22.9-3.6 30.3 5.3 16.2 19.4 33.2 41.6 42.1 65.8 4 10.9.1 23.2-10 29.1l-33.7 16.8c3.9 21 3.9 42.5 0 63.5zm-117.6 21.1c59.2-77-28.7-164.9-105.7-105.7-59.2 77 28.7 164.9 105.7 105.7zm243.4 182.7l-8.2 14.3c-3 5.3-9.4 7.5-15.1 5.4-11.8-4.4-22.6-10.7-32.1-18.6-4.6-3.8-5.8-10.5-2.8-15.7l8.2-14.3c-6.9-8-12.3-17.3-15.9-27.4h-16.5c-6 0-11.2-4.3-12.2-10.3-2-12-2.1-24.6 0-37.1 1-6 6.2-10.4 12.2-10.4h16.5c3.6-10.1 9-19.4 15.9-27.4l-8.2-14.3c-3-5.2-1.9-11.9 2.8-15.7 9.5-7.9 20.4-14.2 32.1-18.6 5.7-2.1 12.1.1 15.1 5.4l8.2 14.3c10.5-1.9 21.2-1.9 31.7 0l8.2-14.3c3-5.3 9.4-7.5 15.1-5.4 11.8 4.4 22.6 10.7 32.1 18.6 4.6 3.8 5.8 10.5 2.8 15.7l-8.2 14.3c6.9 8 12.3 17.3 15.9 27.4h16.5c6 0 11.2 4.3 12.2 10.3 2 12 2.1 24.6 0 37.1-1 6-6.2 10.4-12.2 10.4h-16.5c-3.6 10.1-9 19.4-15.9 27.4l8.2 14.3c3 5.2 1.9 11.9-2.8 15.7-9.5 7.9-20.4 14.2-32.1 18.6-5.7 2.1-12.1-.1-15.1-5.4l-8.2-14.3c-10.4 1.9-21.2 1.9-31.7 0zM501.6 431c38.5 29.6 82.4-14.3 52.8-52.8-38.5-29.6-82.4 14.3-52.8 52.8z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/comment-dots-icon.tsx
pub const COMMENT_DOTS_ICON: IconDescriptor = IconDescriptor {
    name: "comment-dots-icon",
    component_name: "CommentDotsIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/comment-dots-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 512 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 512 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M256 32C114.6 32 0 125.1 0 240c0 49.6 21.4 95 57 130.7C44.5 421.1 2.7 466 2.2 466.5c-2.2 2.3-2.8 5.7-1.5 8.7S4.8 480 8 480c66.3 0 116-31.8 140.6-51.4 32.7 12.3 69 19.4 107.4 19.4 141.4 0 256-93.1 256-208S397.4 32 256 32zM128 272c-17.7 0-32-14.3-32-32s14.3-32 32-32 32 14.3 32 32-14.3 32-32 32zm128 0c-17.7 0-32-14.3-32-32s14.3-32 32-32 32 14.3 32 32-14.3 32-32 32zm128 0c-17.7 0-32-14.3-32-32s14.3-32 32-32 32 14.3 32 32-14.3 32-32 32z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: true,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/counter-terrorist-icon.tsx
pub const COUNTER_TERRORIST_ICON: IconDescriptor = IconDescriptor {
    name: "counter-terrorist-icon",
    component_name: "CounterTerroristIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/counter-terrorist-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 256 256",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 256 256"),
        SvgAttribute::new("color", "black"),
    ],
    nodes: &[
        SvgNode {
            tag: "ellipse",
            attrs: &[
                SvgAttribute::new("cx", "128"),
                SvgAttribute::new("cy", "127.833"),
                SvgAttribute::new("fill", "#5E7B93"),
                SvgAttribute::new("rx", "128"),
                SvgAttribute::new("ry", "127.833"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "ellipse",
            attrs: &[
                SvgAttribute::new("cx", "128.418"),
                SvgAttribute::new("cy", "127.833"),
                SvgAttribute::new("rx", "118.833"),
                SvgAttribute::new("ry", "118.678"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "g",
            attrs: &[
                SvgAttribute::new("fill", "#1E2A31"),
            ],
            children: &[
                SvgNode {
                    tag: "path",
                    attrs: &[
                        SvgAttribute::new("d", "M222.433 133.458s-4.328.891-8.53-.635c8.404-5.596 8.53-11.826 8.53-11.826s-6.365 1.145-9.929-.763c8.146-6.993 8.656-17.548 8.656-17.548s-3.437 1.526-8.912 1.781c8.402-9.41 4.711-18.057 4.711-18.057s-5.603 3.942-12.731 6.739c5.475-14.114 2.8-23.65 2.8-23.65s-6.238 6.993-11.075 9.536c2.672-16.275-1.784-23.523-1.784-23.523s-1.4 4.96-7.384 9.155c-.638-17.293-4.328-18.31-4.328-18.31s-1.656 4.322-4.076 7.12c-1.018-16.657-5.22-17.166-5.22-17.166s-.127 2.798-1.782 7.629c-.255-10.426-7.258-16.275-7.003-14.495s-.891 18.692-.891 18.692 56.861 99.59 22.005 105.936c-9.983 1.817-27.486-4.012-55.999-22.015.51 5.341 1.91 29.119 9.039 41.58 7.131 12.462 17.315 17.293 17.315 17.293s6.112-2.797 4.966-3.434c-1.146-.635-2.929-3.306-.764-2.161 2.164 1.144 2.037.764 2.037.764l2.419-2.036 3.184.382s22.407.509 19.352-1.398c-3.054-1.907-10.694-7.121-10.694-7.121s-16.423-.508 5.603-.127c22.026.382 31.575-15.385 31.575-15.385s-2.929.253-5.984-1.271c12.604-5.088 10.187-9.41 10.187-9.41s-7.003.382-9.168-1.653c15.021-5.722 13.875-14.623 13.875-14.623zM71.348 154.074C36.49 147.729 93.352 48.139 93.352 48.139s-1.146-16.912-.892-18.692c.255-1.78-6.748 4.069-7.002 14.495-1.655-4.831-1.782-7.629-1.782-7.629s-4.202.509-5.221 17.166c-2.419-2.798-4.074-7.12-4.074-7.12s-3.692 1.017-4.329 18.31c-5.983-4.195-7.384-9.155-7.384-9.155s-4.457 7.248-1.783 23.523C56.047 76.493 49.809 69.5 49.809 69.5s-2.674 9.536 2.801 23.65c-7.13-2.797-12.732-6.739-12.732-6.739s-3.692 8.646 4.711 18.057c-5.476-.255-8.912-1.781-8.912-1.781s.509 10.555 8.657 17.548c-3.564 1.907-9.931.763-9.931.763s.128 6.23 8.53 11.826c-4.202 1.525-8.53.635-8.53.635s-1.146 8.901 13.878 14.623c-2.165 2.035-9.168 1.653-9.168 1.653s-2.418 4.322 10.187 9.41c-3.056 1.524-5.984 1.271-5.984 1.271s9.549 15.767 31.575 15.385c22.027-.381 5.602.127 5.602.127s-7.639 5.214-10.693 7.121c-3.057 1.907 19.352 1.398 19.352 1.398l3.184-.382 2.418 2.036s-.126.38 2.038-.764c2.164-1.145.382 1.526-.764 2.161-1.146.637 4.965 3.434 4.965 3.434s10.187-4.831 17.316-17.293c7.13-12.461 8.53-36.239 9.039-41.58-28.515 18.004-46.018 23.833-56 22.015z"),
                    ],
                    children: &[],
                },
            ],
        },
        SvgNode {
            tag: "g",
            attrs: &[
                SvgAttribute::new("fill", "#5A7383"),
            ],
            children: &[
                SvgNode {
                    tag: "path",
                    attrs: &[
                        SvgAttribute::new("d", "M91.172 130.499c-.254 6.866-.509 17.039-.892 19.073-.382 2.034-2.928 4.959-7.384 3.179-5.984-2.034-10.059-10.299-7.767-32.933 5.983-32.933 29.481-84.025 29.481-84.025s-8.855-2.186-10.257 11.038c-1.654.382-2.291-1.779-2.291-1.779s-2.674 2.67-2.165 10.936c-2.674 1.271-3.183-4.705-3.183-4.705s-3.183 3.814-2.291 15.64c-2.165-.381-3.312-4.959-3.312-4.959s-4.455 2.162-3.564 19.709c-3.82-2.416-6.493-8.138-6.493-8.138s-4.202 6.485.382 20.727c-4.966-4.069-7.512-6.485-7.512-6.485s-4.966 8.138 3.819 23.269c-6.748-5.594-11.332-9.79-11.332-9.79s-2.291 5.213 4.457 17.674c-6.238-3.56-12.478-7.884-12.478-7.884s-1.782 8.139 9.167 17.93c-4.201-.891-10.567-2.416-10.567-2.416s.382 7.12 8.021 12.08c-6.748.89-9.167.635-9.167.635s6.11 9.919 15.405 12.588c-8.149 2.798-9.804 3.308-9.804 3.308s.891 4.45 19.226 4.322c.382 1.399-16.425 4.196-16.425 4.196s2.929 6.23 27.247 4.451c-.256 1.906-8.403 5.977-8.403 5.977s13.75.254 14.132.254 27.502-31.153 27.502-31.153l-10.187-7.757c.003-.003-3.816-4.962-13.365-4.962zM211.829 139.272s-2.42.255-9.168-.635c7.64-4.96 8.021-12.08 8.021-12.08s-6.365 1.525-10.567 2.416c10.95-9.791 9.167-17.93 9.167-17.93s-6.238 4.324-12.477 7.884c6.747-12.461 4.457-17.674 4.457-17.674s-4.585 4.196-11.331 9.79c8.784-15.131 3.819-23.269 3.819-23.269s-2.548 2.416-7.512 6.485c4.582-14.241.38-20.727.38-20.727s-2.672 5.722-6.493 8.138c.892-17.547-3.564-19.709-3.564-19.709s-1.146 4.578-3.311 4.959c.891-11.825-2.291-15.64-2.291-15.64s-.509 5.976-3.184 4.705c.51-8.266-2.165-10.936-2.165-10.936s-.636 2.161-2.291 1.779c-1.4-13.224-10.258-11.038-10.258-11.038s23.499 51.093 29.483 84.025c2.291 22.634-1.783 30.898-7.767 32.933-4.457 1.78-7.003-1.145-7.386-3.179-.381-2.034-.636-12.207-.891-19.073-9.549 0-13.369 4.959-13.369 4.959l-10.185 7.757s27.119 31.153 27.502 31.153c.381 0 14.131-.254 14.131-.254s-8.146-4.07-8.402-5.977c24.319 1.779 27.246-4.451 27.246-4.451s-16.807-2.797-16.423-4.196c18.333.128 19.225-4.322 19.225-4.322s-1.656-.51-9.805-3.308c9.299-2.666 15.409-12.585 15.409-12.585z"),
                    ],
                    children: &[],
                },
            ],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "none"),
                SvgAttribute::new("d", "M128.502 105.81v-.042l-.002.042z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#8D9BA4"),
                SvgAttribute::new("d", "m85.512 220.448.04-.072.009-.136-.009.071-.04.137zM80.158 225.21a9.65 9.65 0 0 1-2.323.188 7.44 7.44 0 0 0 2.323-.188z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#5A7383"),
                SvgAttribute::new("d", "M84.66 179.05c-2.675 5.977-5.855 14.686-6.875 46.343 0 .002.033.005.05.005a9.65 9.65 0 0 0 2.323-.188c3.971-.827 5.054-5.174 5.054-5.174s-.085-21.531 6.132-33.738c8.977-17.631 36.987-51.497 36.987-51.497l-.283-.392-5.064-6.983c-.001 0-35.65 45.648-38.324 51.624z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#8D9BA4"),
                SvgAttribute::new("d", "m171.44 220.24.01.136.037.072c-.023-.079-.037-.137-.037-.137l-.01-.071zM179.164 225.397a9.637 9.637 0 0 1-2.321-.188 7.365 7.365 0 0 0 2.321.188z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#8D9BA4"),
                SvgAttribute::new("d", "M184.692 191.003c-2.379-16.445-15.11-32-15.11-32l-29.325-39.207 6.067-13.352-1.484-39.671-4.455-3.18S129.5 96.734 130.198 96.781c1.909.127 3.311 1.398 3.311 4.578 0 4.45-5.007 4.408-5.007 4.408v.042h-.002l.002-.042s-5.01.042-5.01-4.408c0-3.18 1.4-4.451 3.311-4.578.7-.047-10.186-33.188-10.186-33.188l-4.456 3.18-1.485 39.671 6.068 13.352-29.325 39.207s-12.731 15.555-15.109 32c-2.376 16.444-1.824 25.304-1.782 28.99.025 2.128 3.455 5.098 7.258 5.399 1.02-31.657 4.2-40.366 6.875-46.343 2.674-5.976 38.323-51.624 38.323-51.624l5.064 6.983c.176-.203.283-.329.283-.329v-.043h.34v.043l.282.329 5.064-6.983s35.651 45.648 38.323 51.624c2.674 5.977 5.857 14.686 6.876 46.343 3.801-.302 7.233-3.271 7.257-5.399.043-3.686.595-12.546-1.781-28.99z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#5A7383"),
                SvgAttribute::new("d", "m134.018 127.426-5.064 6.983-.282.392s28.01 33.866 36.986 51.497c6.216 12.207 6.131 33.738 6.131 33.738s1.084 4.347 5.055 5.174a9.637 9.637 0 0 0 2.321.188.234.234 0 0 0 .053-.005c-1.019-31.657-4.202-40.366-6.876-46.343-2.673-5.976-38.324-51.624-38.324-51.624zM129.134 145.292h1.138v10.682h-1.138zM126.15 144.885l1.123.178-1.668 10.55-1.124-.179zM122.942 144.021l1.097.305-2.86 10.29-1.096-.304zM135.113 155.435l-1.123.178-1.67-10.549 1.123-.177z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "#5A7383"),
                SvgAttribute::new("d", "m139.502 154.312-1.098.305-2.857-10.292 1.098-.305z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/cross-icon.tsx
pub const CROSS_ICON: IconDescriptor = IconDescriptor {
    name: "cross-icon",
    component_name: "CrossIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/cross-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 16 16",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 16 16"),
        SvgAttribute::new("fill", "currentcolor"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M3.4 1.6 8 6.2l4.6-4.6 1.8 1.8L9.8 8l4.6 4.6-1.8 1.8L8 9.8l-4.6 4.6-1.8-1.8L6.2 8 1.6 3.4z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/database-search-icon.tsx
pub const DATABASE_SEARCH_ICON: IconDescriptor = IconDescriptor {
    name: "database-search-icon",
    component_name: "DatabaseSearchIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/database-search-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 24 24",
    svg_attrs: &[
        SvgAttribute::new("xmlns", "http://www.w3.org/2000/svg"),
        SvgAttribute::new("viewBox", "0 0 24 24"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill", "currentColor"),
                SvgAttribute::new("d", "M11 18.95c-3.23-.23-5-1.5-5-1.95v-2.23c1.13.55 2.5.92 4 1.1c0-.66.04-1.33.21-1.98c-1.71-.22-3.24-.73-4.21-1.44V9.64c1.43.81 3.5 1.33 5.82 1.36c.03-.03.05-.07.08-.1c2.2-2.19 5.6-2.49 8.1-.87V7c0-2.21-3.58-4-8-4S4 4.79 4 7v10c0 2.21 3.59 4 8 4c.34 0 .68 0 1-.03c-.38-.25-.76-.53-1.1-.87c-.35-.36-.65-.74-.9-1.15M12 5c3.87 0 6 1.5 6 2s-2.13 2-6 2s-6-1.5-6-2s2.13-2 6-2m8.31 12.9c.44-.69.69-1.52.69-2.4c0-2.5-2-4.5-4.5-4.5S12 13 12 15.5s2 4.5 4.5 4.5c.87 0 1.69-.25 2.38-.68L22 22.39L23.39 21l-3.08-3.1m-3.81.1a2.5 2.5 0 0 1 0-5a2.5 2.5 0 0 1 0 5Z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: false,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/dem-file-icon.tsx
pub const DEM_FILE_ICON: IconDescriptor = IconDescriptor {
    name: "dem-file-icon",
    component_name: "DemFileIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/dem-file-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 548.29 548.291",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 548.29 548.291"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M161.503,298.62c0.205-28.469-16.464-43.524-43.106-43.524c-6.911,0-11.383,0.62-14.034,1.221V346\n\t\tc2.651,0.618,6.919,0.618,10.777,0.618C143.212,346.808,161.503,331.354,161.503,298.62z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M486.205,196.116h-13.166V132.59c0-0.399-0.062-0.795-0.109-1.2c-0.021-2.52-0.828-4.997-2.556-6.96L364.656,3.677\n\t\tc-0.031-0.031-0.064-0.044-0.085-0.075c-0.629-0.704-1.364-1.29-2.141-1.796c-0.231-0.154-0.462-0.283-0.704-0.419\n\t\tc-0.672-0.365-1.386-0.672-2.121-0.893c-0.199-0.052-0.377-0.134-0.576-0.186C358.229,0.118,357.4,0,356.562,0H96.757\n\t\tC84.893,0,75.256,9.649,75.256,21.502v174.613H62.093c-16.972,0-30.733,13.756-30.733,30.733v159.812\n\t\tc0,16.961,13.761,30.731,30.733,30.731h13.163V526.79c0,11.854,9.637,21.501,21.501,21.501h354.777\n\t\tc11.853,0,21.502-9.647,21.502-21.501V417.392H486.2c16.966,0,30.729-13.771,30.729-30.731V226.849\n\t\tC516.93,209.872,503.177,196.116,486.205,196.116z M96.757,21.502h249.053v110.006c0,5.943,4.818,10.751,10.751,10.751h94.973\n\t\tv53.861H96.757V21.502z M296.309,286.204v25.203h-50.426v32.551h56.326v25.418h-87.44V232.327h84.595v25.42h-53.477v28.463h50.421\n\t\tV286.204z M73.251,368.771V234.153c11.391-1.826,26.244-2.842,41.89-2.842c26.034,0,42.914,4.669,56.132,14.636\n\t\tc14.229,10.575,23.179,27.451,23.179,51.653c0,26.227-9.554,44.327-22.772,55.52c-14.444,11.984-36.397,17.69-63.248,17.69\n\t\tC92.371,370.798,80.986,369.795,73.251,368.771z M451.534,520.962H96.757v-103.57h354.777V520.962z M441.286,369.375l-2.025-52.463\n\t\tc-0.62-16.467-1.233-36.394-1.233-56.329h-0.604c-4.268,17.489-9.963,37.01-15.255,53.069l-16.672,53.492h-24.188l-14.651-53.084\n\t\tc-4.467-16.062-9.151-35.591-12.405-53.477h-0.408c-0.81,18.497-1.429,39.651-2.436,56.728l-2.441,52.063h-28.667l8.733-137.049\n\t\th41.283l13.427,45.757c4.273,15.852,8.535,32.934,11.592,48.998h0.603c3.869-15.854,8.541-33.965,13.019-49.209l14.642-45.546\n\t\th40.462l7.518,137.049H441.286z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/download-icon.tsx
pub const DOWNLOAD_ICON: IconDescriptor = IconDescriptor {
    name: "download-icon",
    component_name: "DownloadIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/download-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 512 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 512 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M216 0h80c13.3 0 24 10.7 24 24v168h87.7c17.8 0 26.7 21.5 14.1 34.1L269.7 378.3c-7.5 7.5-19.8 7.5-27.3 0L90.1 226.1c-12.6-12.6-3.7-34.1 14.1-34.1H192V24c0-13.3 10.7-24 24-24zm296 376v112c0 13.3-10.7 24-24 24H24c-13.3 0-24-10.7-24-24V376c0-13.3 10.7-24 24-24h146.7l49 49c20.1 20.1 52.5 20.1 72.6 0l49-49H488c13.3 0 24 10.7 24 24zm-124 88c0-11-9-20-20-20s-20 9-20 20 9 20 20 20 20-9 20-20zm64 0c0-11-9-20-20-20s-20 9-20 20 9 20 20 20 20-9 20-20z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: true,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/drag-icon.tsx
pub const DRAG_ICON: IconDescriptor = IconDescriptor {
    name: "drag-icon",
    component_name: "DragIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/drag-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 512 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 512 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M458.667,192H352c-5.888,0-10.667,4.779-10.667,10.667s4.779,10.667,10.667,10.667h106.667c17.643,0,32,14.357,32,32\n\t\t\tv213.333c0,17.643-14.357,32-32,32H245.333c-17.643,0-32-14.357-32-32v-85.333c0-5.888-4.779-10.667-10.667-10.667\n\t\t\tS192,367.445,192,373.333v85.333C192,488.064,215.936,512,245.333,512h213.333C488.064,512,512,488.064,512,458.667V245.333\n\t\t\tC512,215.936,488.064,192,458.667,192z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M160,298.667h-10.667c-5.888,0-10.667,4.779-10.667,10.667S143.445,320,149.333,320H160\n\t\t\tc5.888,0,10.667-4.779,10.667-10.667S165.888,298.667,160,298.667z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M62.741,0h-9.408C48.235,0,43.2,0.725,38.357,2.133c-5.653,1.664-8.896,7.595-7.253,13.248\n\t\t\t\tc1.365,4.651,5.632,7.659,10.24,7.659c1.003,0,2.005-0.128,3.008-0.427c2.901-0.853,5.909-1.28,8.981-1.28h9.408\n\t\t\t\tc5.909,0,10.667-4.779,10.667-10.667S68.629,0,62.741,0z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M21.333,257.216v-21.568c0-5.888-4.779-10.667-10.667-10.667S0,229.76,0,235.648v21.568\n\t\t\t\tc0,5.888,4.779,10.667,10.667,10.667S21.333,263.104,21.333,257.216z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M10.667,203.179c5.888,0,10.667-4.779,10.667-10.667v-21.568c0-5.888-4.779-10.667-10.667-10.667S0,165.056,0,170.944\n\t\t\t\tv21.568C0,198.4,4.779,203.179,10.667,203.179z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M10.667,73.792c5.888,0,10.667-4.779,10.667-10.667v-9.792c0-2.965,0.405-5.888,1.195-8.704\n\t\t\t\tc1.6-5.675-1.685-11.563-7.36-13.163c-5.632-1.685-11.563,1.664-13.163,7.36C0.683,43.541,0,48.427,0,53.333v9.792\n\t\t\t\tC0,69.013,4.779,73.792,10.667,73.792z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M10.667,138.496c5.888,0,10.667-4.779,10.667-10.667v-21.568c0-5.888-4.779-10.667-10.667-10.667S0,100.373,0,106.261\n\t\t\t\tv21.568C0,133.717,4.779,138.496,10.667,138.496z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M44.587,297.451c-5.163-1.472-9.941-4.267-13.781-8.085c-4.16-4.16-10.923-4.117-15.083,0.043\n\t\t\t\tc-4.16,4.181-4.139,10.944,0.043,15.083c6.4,6.379,14.357,11.029,22.997,13.483c0.981,0.277,1.963,0.405,2.923,0.405\n\t\t\t\tc4.629,0,8.917-3.051,10.24-7.744C53.547,304.96,50.261,299.051,44.587,297.451z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M307.605,51.968c0.981,0,1.984-0.128,2.987-0.448c5.653-1.664,8.917-7.573,7.253-13.227\n\t\t\t\tc-2.517-8.619-7.253-16.533-13.675-22.891c-4.181-4.139-10.944-4.117-15.083,0.085c-4.139,4.181-4.096,10.944,0.085,15.083\n\t\t\t\tc3.84,3.84,6.699,8.576,8.192,13.717C298.731,48.939,302.976,51.968,307.605,51.968z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M256.832,0h-21.568c-5.888,0-10.667,4.779-10.667,10.667s4.779,10.667,10.667,10.667h21.568\n\t\t\t\tc5.888,0,10.667-4.779,10.667-10.667S262.72,0,256.832,0z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M106.219,298.667H84.651c-5.888,0-10.667,4.779-10.667,10.667S78.763,320,84.651,320h21.568\n\t\t\t\tc5.888,0,10.667-4.779,10.667-10.667S112.107,298.667,106.219,298.667z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M309.333,73.6c-5.888,0-10.667,4.779-10.667,10.667v21.568c0,5.888,4.779,10.667,10.667,10.667S320,111.723,320,105.835\n\t\t\t\tV84.267C320,78.357,315.221,73.6,309.333,73.6z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M192.149,0h-21.568c-5.909,0-10.667,4.779-10.667,10.667s4.779,10.667,10.667,10.667h21.547\n\t\t\t\tc5.909,0,10.688-4.779,10.688-10.667S198.037,0,192.149,0z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M127.445,0h-21.568c-5.888,0-10.667,4.779-10.667,10.667s4.779,10.667,10.667,10.667h21.568\n\t\t\t\tc5.888,0,10.667-4.779,10.667-10.667S133.333,0,127.445,0z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M309.333,138.667c-5.888,0-10.667,4.779-10.667,10.667V160c0,5.888,4.779,10.667,10.667,10.667S320,165.888,320,160\n\t\t\tv-10.667C320,143.445,315.221,138.667,309.333,138.667z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M349.952,185.515l-33.067-33.067c-12.971-12.971-34.112-12.971-47.083,0c-3.883,3.883-6.613,8.512-8.171,13.419\n\t\t\tc-11.627-4.053-25.536-1.045-34.496,7.915c-4.885,4.885-7.915,10.923-9.131,17.237c-10.176-1.429-20.8,2.027-28.203,9.429\n\t\t\tc-7.083,7.083-10.304,16.576-9.664,25.856c-7.189,0.981-13.824,4.245-19.029,9.451c-6.293,6.293-9.749,14.656-9.749,23.552\n\t\t\ts3.456,17.28,9.749,23.552l9.557,9.557v38.251C170.667,360.064,194.603,384,224,384h43.733C331.84,384,384,331.84,384,267.733\n\t\t\tC384,236.693,371.904,207.488,349.952,185.515z M267.733,362.667H224c-17.643,0-32-14.357-32-32v-16.917l24.469,24.469\n\t\t\tc4.16,4.16,10.923,4.16,15.083,0c2.069-2.091,3.115-4.821,3.115-7.552c0-2.731-1.045-5.461-3.115-7.552l-55.36-55.36\n\t\t\tc-2.261-2.24-3.499-5.269-3.499-8.448c0-3.179,1.237-6.187,3.499-8.448c4.523-4.523,12.395-4.523,16.917,0l23.36,23.36\n\t\t\tc4.16,4.16,10.923,4.16,15.083,0c2.069-2.091,3.115-4.821,3.115-7.552c0-2.731-1.045-5.461-3.115-7.531l-26.667-26.667\n\t\t\tc-4.672-4.672-4.672-12.245,0-16.917c4.523-4.523,12.395-4.523,16.917,0l16,16c4.16,4.16,10.923,4.16,15.083,0\n\t\t\tc2.069-2.091,3.115-4.821,3.115-7.552s-1.045-5.461-3.115-7.531l-10.667-10.667c-4.672-4.672-4.672-12.245,0-16.917\n\t\t\tc4.523-4.523,12.395-4.523,16.917,0l10.667,10.667c4.16,4.16,10.923,4.16,15.083,0c2.069-2.091,3.115-4.821,3.115-7.552\n\t\t\ts-1.045-5.461-3.136-7.552c-2.261-2.24-3.499-5.248-3.499-8.448s1.259-6.208,3.52-8.448c4.672-4.672,12.245-4.672,16.917,0\n\t\t\tl33.067,33.067c17.92,17.92,27.797,41.771,27.797,67.115C362.667,320.085,320.085,362.667,267.733,362.667z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/elimination-headshot-icon.tsx
pub const ELIMINATION_HEADSHOT_ICON: IconDescriptor = IconDescriptor {
    name: "elimination-headshot-icon",
    component_name: "EliminationHeadshotIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/elimination-headshot-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 32 32",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 32 32"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill-rule", "evenodd"),
                SvgAttribute::new("clip-rule", "evenodd"),
                SvgAttribute::new("d", "M28.443 16.63c.02-1.734-.59-1.773-.629-2.836-.021-.533.044-2.025 0-3.465-.045-1.434-.198-2.816-.315-3.15-.236-.67-.504-1.773-2.52-3.464C22.773 1.863 18.52.289 16.159.25 13.796.21 11.04 1.392 8.913 2.77 6.787 4.147 6.275 4.738 5.449 5.92c-.828 1.181-1.143 2.007-.946 4.095.197 2.086.244 1.535.315 3.465.06 1.594-.665 2.088-.63 3.15.052 1.586.648 1.917.63 2.52-.013.396-.709.893-.63 2.205.08 1.336.354 1.693 2.835 3.15 1.61.945 3.504 1.299 3.465 1.889-.058.865-.275 2.285-.314 3.15-.039.867.354.945 1.259 1.26.907.316 3.032.984 5.356.945 2.323-.039 3.308-.512 4.41-.945 1.102-.432 1.26-.826 1.26-1.574s-.63-2.283-.63-2.836c0-.551 1.89-1.141 4.095-2.205 2.206-1.063 2.18-2.125 2.206-2.834.047-1.338-.631-1.654-.631-2.205 0-1.076.932-1.259.944-2.52zM16.317 3.807a3.08 3.08 0 1 1 0 6.162 3.08 3.08 0 1 1 0-6.162zM9.858 19.875c-1.103.039-3.465.039-3.465-3.151 0-4.42 2.362-4.922 4.095-5.041 1.733-.117 1.969-.314 2.836.316 1.556 1.131 1.456 3.137.944 4.725-.375 1.163-.788 1.614-1.575 2.206-.787.59-1.732.904-2.835.945zm7.246 5.039-.434-1.607-.67.006-.472 1.602c-1.812-.492-2.54-1.221-2.52-2.205.02-.984.571-2.008 1.574-2.834 1.005-.828 1.167-.955 1.891-.945.691.01.752.143 1.26.629 1.097 1.051 1.807 1.752 1.891 3.15.082 1.376-1.517 2.145-2.52 2.204zm5.669-5.039c-1.103-.041-2.047-.355-2.835-.945-.787-.592-1.252-1.027-1.575-2.206-.407-1.484-.61-3.594.947-4.724.866-.631 1.102-.434 2.835-.316 1.731.119 4.095.621 4.095 5.041-.001 3.189-2.364 3.189-3.467 3.15z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/elimination-icon.tsx
pub const ELIMINATION_ICON: IconDescriptor = IconDescriptor {
    name: "elimination-icon",
    component_name: "EliminationIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/elimination-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 32 32",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 32 32"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill-rule", "evenodd"),
                SvgAttribute::new("clip-rule", "evenodd"),
                SvgAttribute::new("d", "M28.443 16.724c.02-1.733-.59-1.772-.629-2.835-.021-.532.044-2.025 0-3.464-.045-1.434-.198-2.817-.315-3.15-.236-.669-.504-1.773-2.52-3.465C22.773 1.959 18.52.384 16.159.345c-2.363-.04-5.119 1.142-7.246 2.52-2.126 1.378-2.638 1.969-3.464 3.15-.828 1.181-1.143 2.008-.946 4.095.197 2.087.244 1.537.315 3.465.06 1.595-.665 2.088-.63 3.15.052 1.587.648 1.916.63 2.52-.013.396-.709.893-.63 2.205.08 1.336.354 1.693 2.835 3.15 1.61.945 3.504 1.299 3.465 1.89-.058.865-.275 2.284-.314 3.15-.039.866.354.945 1.259 1.26.907.315 3.032.984 5.356.945 2.323-.04 3.308-.512 4.41-.945 1.102-.433 1.26-.827 1.26-1.575s-.63-2.283-.63-2.835c0-.551 1.89-1.142 4.095-2.205 2.206-1.063 2.18-2.125 2.206-2.835.047-1.338-.631-1.653-.631-2.205 0-1.077.932-1.261.944-2.521zm-18.585 3.15c-1.103.04-3.465.04-3.465-3.15 0-4.419 2.362-4.922 4.095-5.04 1.733-.118 1.969-.315 2.836.315 1.556 1.132 1.456 3.137.944 4.725-.375 1.163-.788 1.614-1.575 2.205s-1.732.905-2.835.945zm7.246 5.04-.434-1.608-.67.007-.472 1.602c-1.812-.492-2.54-1.22-2.52-2.205.02-.984.571-2.008 1.574-2.835 1.005-.827 1.167-.955 1.891-.945.691.01.752.144 1.26.63 1.097 1.051 1.807 1.751 1.891 3.15.082 1.376-1.517 2.145-2.52 2.204zm5.669-5.04c-1.103-.04-2.047-.354-2.835-.945-.787-.591-1.252-1.027-1.575-2.205-.407-1.483-.61-3.593.946-4.725.866-.63 1.102-.433 2.835-.315 1.731.118 4.095.621 4.095 5.04 0 3.19-2.363 3.19-3.466 3.15z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/ellipsis-vertical-icon.tsx
pub const ELLIPSIS_VERTICAL_ICON: IconDescriptor = IconDescriptor {
    name: "ellipsis-vertical-icon",
    component_name: "EllipsisVerticalIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/ellipsis-vertical-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 640 640",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 640 640"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M320 208C289.1 208 264 182.9 264 152C264 121.1 289.1 96 320 96C350.9 96 376 121.1 376 152C376 182.9 350.9 208 320 208zM320 432C350.9 432 376 457.1 376 488C376 518.9 350.9 544 320 544C289.1 544 264 518.9 264 488C264 457.1 289.1 432 320 432zM376 320C376 350.9 350.9 376 320 376C289.1 376 264 350.9 264 320C264 289.1 289.1 264 320 264C350.9 264 376 289.1 376 320z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/eraser-icon.tsx
pub const ERASER_ICON: IconDescriptor = IconDescriptor {
    name: "eraser-icon",
    component_name: "EraserIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/eraser-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 640 640",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 640 640"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M210.5 480L333.5 480L398.8 414.7L225.3 241.2L98.6 367.9L210.6 479.9zM256 544L210.5 544C193.5 544 177.2 537.3 165.2 525.3L49 409C38.1 398.1 32 383.4 32 368C32 352.6 38.1 337.9 49 327L295 81C305.9 70.1 320.6 64 336 64C351.4 64 366.1 70.1 377 81L559 263C569.9 273.9 576 288.6 576 304C576 319.4 569.9 334.1 559 345L424 480L544 480C561.7 480 576 494.3 576 512C576 529.7 561.7 544 544 544L256 544z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/exclamation-triangle-icon.tsx
pub const EXCLAMATION_TRIANGLE_ICON: IconDescriptor = IconDescriptor {
    name: "exclamation-triangle-icon",
    component_name: "ExclamationTriangleIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/exclamation-triangle-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 576 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 576 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M569.517 440.013C587.975 472.007 564.806 512 527.94 512H48.054c-36.937 0-59.999-40.055-41.577-71.987L246.423 23.985c18.467-32.009 64.72-31.951 83.154 0l239.94 416.028zM288 354c-25.405 0-46 20.595-46 46s20.595 46 46 46 46-20.595 46-46-20.595-46-46-46zm-43.673-165.346l7.418 136c.347 6.364 5.609 11.346 11.982 11.346h48.546c6.373 0 11.635-4.982 11.982-11.346l7.418-136c.375-6.874-5.098-12.654-11.982-12.654h-63.383c-6.884 0-12.356 5.78-11.981 12.654z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: true,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/expired-icon.tsx
pub const EXPIRED_ICON: IconDescriptor = IconDescriptor {
    name: "expired-icon",
    component_name: "ExpiredIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/expired-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 100 100",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 100 100"),
    ],
    nodes: &[
        SvgNode {
            tag: "polygon",
            attrs: &[
                SvgAttribute::new("points", "48.87 18.19 42.87 18.19 42.87 43.15 26.5 43.15 26.5 49.15 48.87 49.15 48.87 18.19"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M87.55,53.17A42.84,42.84,0,1,0,53.17,87.55,24.57,24.57,0,1,0,87.55,53.17ZM45.42,82.26A36.84,36.84,0,1,1,82.26,45.42,37.29,37.29,0,0,1,82,50,24.56,24.56,0,0,0,50,82,37.26,37.26,0,0,1,45.42,82.26Zm27.42,9.16A18.58,18.58,0,1,1,91.42,72.85,18.6,18.6,0,0,1,72.85,91.42Z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: true,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/explosion-icon.tsx
pub const EXPLOSION_ICON: IconDescriptor = IconDescriptor {
    name: "explosion-icon",
    component_name: "ExplosionIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/explosion-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 30.093 28.943",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 30.093 28.943"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill-rule", "evenodd"),
                SvgAttribute::new("clip-rule", "evenodd"),
                SvgAttribute::new("d", "m11.976 9.917 1.117 3.809-3.433.302 2.838 2.314-1.419 2.688 2.688-1.344.3 2.988 1.939-2.541 2.389 1.942-.67-2.611 3.061-.971-2.612-1.419 2.09-3.064-3.21.896-.298-3.583-1.868 3.286-2.912-2.692zm6.281-8.554.674 8.091 7.249-2.021-4.722 6.91 5.902 3.207-6.91 2.188 1.514 5.9-5.394-4.381-4.382 5.729-.674-6.743-6.069 3.035 3.202-6.069-6.407-5.228 7.755-.674-2.527-8.596 6.575 6.069 4.214-7.417zm-3.779 14.373-.971-.792 1.172-.1-.382-1.303.997.921.636-1.122.101 1.223 1.097-.306-.711 1.046.892.481-1.047.334.229.893-.815-.666-.662.87-.104-1.02-.917.46.485-.919z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/file-corrupted-icon.tsx
pub const FILE_CORRUPTED_ICON: IconDescriptor = IconDescriptor {
    name: "file-corrupted-icon",
    component_name: "FileCorruptedIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/file-corrupted-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 24 24",
    svg_attrs: &[
        SvgAttribute::new("fill", "none"),
        SvgAttribute::new("viewBox", "0 0 24 24"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("clip-rule", "evenodd"),
                SvgAttribute::new("d", "m12.25 2.83364c-.4603-.07769-1.0878-.08359-2.2175-.08359-1.91734 0-3.28019.00158-4.31346.13982-1.01229.13544-1.59399.3895-2.0168.81217-.42336.42322-.67709 1.00285-.8124 2.00889-.13821 1.02765-.1398 2.38229-.1398 4.28917v1.9396c0 .085.00002.1397.00067.1804.00044.0273.00108.0393.00122.0421.0211.1711.20595.2705.36076.1928.00238-.0015.01277-.0076.03575-.0224.03424-.022.07983-.0524.15051-.0995 1.03071-.6869 2.37343-.6869 3.40414 0 .78654.5242 1.81128.5242 2.59783 0 1.03068-.6869 2.37338-.6869 3.40408 0 .7866.5242 1.8113.5242 2.5979 0 1.0307-.6869 2.3734-.6869 3.4041 0 .7679.5118 1.7629.5239 2.5416.0363-.0155-.7158-.0614-1.1633-.1664-1.5193h-3.1358c-1.1329 0-2.0586 0-2.7895-.0983-.7639-.1027-1.4263-.325-1.955-.85365-.5287-.5287-.7509-1.19103-.8536-1.95498-.0983-.73087-.0983-1.6566-.0983-2.78943zm1.5.77257v1.39384c0 1.19971.0016 2.02405.0849 2.64324.0803.59762.2242.89066.4277 1.0942s.4966.34737 1.0942.42772c.6192.08325 1.4435.08484 2.6432.08484h2.0256c-.2966-.28753-.6765-.63204-1.1698-1.0759l-3.9601-3.5629c-.4878-.43886-.8502-.76228-1.1457-1.00504zm-3.5719-2.35619c1.3851-.00036 2.2799-.0006 3.1034.3153.8235.31592 1.4856.91194 2.5101 1.83418.0354.03183.0712.06404.1074.09665l3.9601 3.56289c.0421.03794.0838.07539.1249.11239 1.1841 1.06462 1.9497 1.75306 2.3616 2.67751.3194.71706.3858 1.47186.4042 2.46456.0088.4726-.227.9105-.6131 1.1678-1.2903.8599-2.9712.8599-4.2616 0-.5269-.3512-1.2134-.3512-1.7404 0-1.2903.8599-2.9712.8599-4.2615 0-.527-.3512-1.2135-.3512-1.7404 0-1.29033.8599-2.97127.8599-4.26158 0-.52694-.3512-1.21346-.3512-1.7404 0-.01017.0068-.02033.0136-.03047.0203-.10519.0703-.20814.139-.29615.1845-1.0903.5635-2.40762-.1408-2.54342-1.361-.01096-.0985-.01086-.2223-.01076-.3487.00001-.0122.00002-.0244.00002-.0367v-1.99608c-.00002-1.83775-.00003-3.29339.15319-4.43262.15768-1.17247.48992-2.12144 1.23852-2.86979.74915-.74891 1.70151-1.08063 2.87837-1.23809 1.1443-.1531 2.60763-.15309 4.45608-.15307h.0563c.0491 0 .0977-.00001.1456-.00003zm-4.30688 16.23128c-.52694-.3512-1.21346-.3512-1.7404 0l-.6262.4173c-.26795.1786-.41314.2769-.51159.3613-.04291.0368-.062.0589-.07014.0695-.0063.0081-.0083.0122-.01048.0178l-.00052.0013c-.00687.0175-.01278.0324-.0067.0961.00937.098.03864.2278.10268.4964.14725.6178.36887 1.0317.69437 1.3571.42339.4232 1.00331.6769 2.0098.8122 1.02804.1382 2.38318.1398 4.29066.1398h4.0013c1.9074 0 3.2625-.0016 4.2906-.1398 1.0065-.1353 1.5864-.389 2.0098-.8122.4733-.4732.7293-1.135.8515-2.3478-1.0902.3419-2.2986.1855-3.2808-.469-.5269-.3512-1.2134-.3512-1.7404 0-1.2903.8599-2.9712.8599-4.2615 0-.527-.3512-1.2135-.3512-1.7404 0-1.29033.8599-2.97127.8599-4.26158 0zm-2.57227-1.2482c1.03071-.6869 2.37343-.6869 3.40414 0 .78654.5242 1.81128.5242 2.59783 0 1.03068-.6869 2.37338-.6869 3.40408 0 .7866.5242 1.8113.5242 2.5979 0 1.0307-.6869 2.3734-.6869 3.4041 0 .7866.5242 1.8113.5242 2.5978 0 .6169-.4111 1.4473.0474 1.4163.7958-.0781 1.8826-.3267 3.3008-1.3562 4.33-.7486.7483-1.6978 1.0804-2.8705 1.238-1.1396.1532-2.5956.1532-4.434.1532h-4.11418c-1.83837 0-3.29444 0-4.43399-.1532-1.17273-.1576-2.12191-.4897-2.87048-1.238-.56699-.5668-.89803-1.2521-1.093-2.0701-.00676-.0284-.01371-.057-.02072-.0859-.10078-.4161-.21494-.8873-.01164-1.4045.11518-.293.29746-.5033.50009-.677.17607-.1511.39927-.2998.62772-.452z"),
                SvgAttribute::new("fill", "currentColor"),
                SvgAttribute::new("fill-rule", "evenodd"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: true,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/flag-icon.tsx
pub const FLAG_ICON: IconDescriptor = IconDescriptor {
    name: "flag-icon",
    component_name: "FlagIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/flag-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 48 48",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 48 48"),
    ],
    nodes: &[
        SvgNode {
            tag: "line",
            attrs: &[
                SvgAttribute::new("x1", "8"),
                SvgAttribute::new("x2", "8"),
                SvgAttribute::new("y1", "47"),
                SvgAttribute::new("y2", "1"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M8,3S18.13,0.06,27,4,44,2,44,2V22s-8.12,5.94-17,2S8,23,8,23"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/flashbang-assist-icon.tsx
pub const FLASHBANG_ASSIST_ICON: IconDescriptor = IconDescriptor {
    name: "flashbang-assist-icon",
    component_name: "FlashbangAssistIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/flashbang-assist-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 30.875 29.661",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 30.875 29.661"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("fill-rule", "evenodd"),
                SvgAttribute::new("d", "m19.97 17.462-.462-1.715-1.28 1.279-1.251-.054-1.278 1.278-.271-.271-1.307 1.306.271.272-1.36 1.36-.271-.272-1.307 1.307.272.272-1.36 1.36-.272-.272-1.307 1.307.272.271-1.252 1.252-.463 1.769-.925.924c-.255.255-.508.254-.762 0L.814 23.992c-.254-.254-.255-.508 0-.763l.925-.925 1.742-.49 1.252-1.252.3.3 1.307-1.306-.3-.3 1.36-1.36.3.3 1.307-1.307-.3-.3 1.36-1.36.3.3 1.306-1.307-.3-.3 1.278-1.278-.027-1.225 1.742-1.742c.254-.254.508-.253.762.001l.381.38 1.524.109L18.12 9.08c-.381-.49-.39-.916-.028-1.278.235-.236.472-.31.708-.219.146.036.354.19.626.463l2.993 2.993-1.524 6.586-8.571 8.571-1.905-.652c-.272-.091-.381-.254-.326-.49.072-.254.262-.372.57-.354.272.018.636.09 1.089.217l.572.191 7.646-7.646z"),
            ],
            children: &[],
        },
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M30.253 22.324h-3.932v-4.092h-2.61v4.092H19.78v2.61h3.931v4.093h2.61v-4.093h3.932z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/focus-icon.tsx
pub const FOCUS_ICON: IconDescriptor = IconDescriptor {
    name: "focus-icon",
    component_name: "FocusIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/focus-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 24 24",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 24 24"),
    ],
    nodes: &[
        SvgNode {
            tag: "g",
            attrs: &[
                SvgAttribute::new("fill", "none"),
                SvgAttribute::new("stroke", "currentColor"),
                SvgAttribute::new("stroke-linecap", "round"),
                SvgAttribute::new("stroke-linejoin", "round"),
                SvgAttribute::new("stroke-width", "2"),
            ],
            children: &[
                SvgNode {
                    tag: "circle",
                    attrs: &[
                        SvgAttribute::new("cx", "12"),
                        SvgAttribute::new("cy", "12"),
                        SvgAttribute::new("r", ".5"),
                        SvgAttribute::new("fill", "currentColor"),
                    ],
                    children: &[],
                },
                SvgNode {
                    tag: "path",
                    attrs: &[
                        SvgAttribute::new("d", "M5 12a7 7 0 1 0 14 0a7 7 0 1 0-14 0m7-9v2m-9 7h2m7 7v2m7-9h2"),
                    ],
                    children: &[],
                },
            ],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/folder-icon.tsx
pub const FOLDER_ICON: IconDescriptor = IconDescriptor {
    name: "folder-icon",
    component_name: "FolderIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/folder-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 512 512",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 512 512"),
    ],
    nodes: &[
        SvgNode {
            tag: "path",
            attrs: &[
                SvgAttribute::new("d", "M464 128H272l-64-64H48C21.49 64 0 85.49 0 112v288c0 26.51 21.49 48 48 48h416c26.51 0 48-21.49 48-48V176c0-26.51-21.49-48-48-48z"),
            ],
            children: &[],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: false,
    accepts_spread_props: true,
};

// Ported from: rust-candidate/upstream/cs-demo-manager/src/ui/icons/headshot-icon.tsx
pub const HEADSHOT_ICON: IconDescriptor = IconDescriptor {
    name: "headshot-icon",
    component_name: "HeadshotIcon",
    source_path: "rust-candidate/upstream/cs-demo-manager/src/ui/icons/headshot-icon.tsx",
    category: IconCategory::General,
    view_box: "0 0 32 32",
    svg_attrs: &[
        SvgAttribute::new("viewBox", "0 0 32 32"),
    ],
    nodes: &[
        SvgNode {
            tag: "g",
            attrs: &[],
            children: &[
                SvgNode {
                    tag: "path",
                    attrs: &[
                        SvgAttribute::new("d", "M28.437 10.648h3.149v.861h-3.149zM27.59 9.549l1.757-1.78.611.604-1.756 1.78zM27.85 12.723l.605-.612 1.778 1.76-.605.61zM26.552 13.394l.776-.37.717 1.505-.776.37zM26.423 8.62l.897-1.406.725.463-.897 1.405zM27.299 10.939l-2.667-1.046-7.114.018c-.267-.822-1.557-2.424-1.92-2.813-.364-.387-1.284-1.21-2.375-1.742-1.09-.534-2.592-.97-4.044-1.065a9.17 9.17 0 0 0-3.608.507c-.897.315-2.203 1.041-3.246 2.203C1.283 8.164.654 10.369.654 12.888c0 1.769 1.454 5.959 1.345 7.666l-.292 2.761c-.218.945-.289 2.145-.289 2.145.447.532 1.925 2.204 3.475 3.366 1.551 1.162 3.658 2.76 5.693 2.737 2.034-.023 2.494-.436 3.365-.896.872-.461 1.042-.824 1.17-1.164.127-.339-.103-.774-.249-1.234-.144-.461.024-.872.249-1.042.223-.169.574-.533.914-.823.339-.292.702-1.042.896-1.599.193-.558.557-2.108.774-2.642.218-.532.823-1.912.993-2.398.17-.484.146-1.622-.072-2.249-.218-.627-.218-1.213-.146-1.966.073-.751.508-.994.508-2.378 0-.31-.104-.683-.304-1.057l5.978-.026 2.637-1.15zM8.491 13.291l-1.089 1.236-1.332-.97-.921.631-.582-1.696-.677-.047.073-1.066-1.623-.486v-.072l1.283-.751-.411-1.356h1.694l.243-1.26.993.437.775-1.091.485 1.042 1.478-.315.314 1.284 1.891 1.283-.944 1.066.944.993-1.43.266-.12 1.188-1.044-.316zm3.643 3.157c-.724-.062-1.574-.509-1.84-.896-.267-.387-.363-1.018 0-1.308.363-.29 1.138-.896 2.325-.774 1.188.121 1.938.881 1.889 1.481-.048.601-.461.988-.896 1.183-.437.192-1.19.339-1.478.314zm4.991 6.612s-.112.294-.291.436c-.483.388-.558.437-.848.461-.291.024-.8 0-1.09 0s-.727-.218-1.065-.389c-.339-.169-.823-.678-.921-.75-.097-.073-.351-.416-.169-.557.287-.224.727-.606 1.066-.679.338-.073.762-.193 1.313-.193.552 0 1.35-.049 1.641.096.291.146.581.484.581.655 0 .171-.217.92-.217.92zm1.477-8.573c.068.252-.28.704-.34.969-.097.436.024.703 0 .992-.023.291-.217.412-.217.412s-.218-.097-.534-.218c-.315-.121-.75-.483-.75-.775 0-.291.024-.702.315-.969.291-.266.8-.604 1.14-.63.338-.024.3-.097.386.219z"),
                    ],
                    children: &[],
                },
            ],
        },
    ],
    accepts_size_prop: false,
    accepts_ref_prop: true,
    accepts_spread_props: true,
};
