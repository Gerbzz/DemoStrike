//! Unit tests for shard `ui_rest_part_8` (all 113 upstream files under `ui/icons/`).

use std::collections::BTreeSet;

use super::{
    ALL_ICONS, COMPOSITE_COMPONENTS, GENERAL_ICONS, IconCategory, PORTED_SOURCE_FILES,
    ROUND_END_REASON_ICON_COMPONENT, RoundEndReason, RoundIconInput, SvgIconError, SvgProps,
    TeamNumber, WEAPON_ICONS, get_round_end_reason_icon, get_team_color, icons_by_category,
    is_known_source_path, lookup_icon, lookup_icon_by_source_path, lookup_weapon_icon,
    ported_source_count, registry_manifest_json, registry_snapshot, render_icon_svg,
    render_round_end_reason_icon,
};

#[test]
fn manifest_contains_exact_113_unique_entries() {
    assert_eq!(ported_source_count(), 113);
    assert_eq!(PORTED_SOURCE_FILES.len(), 113);

    let unique: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    assert_eq!(unique.len(), 113, "duplicate path found in PORTED_SOURCE_FILES");

    for path in PORTED_SOURCE_FILES {
        assert!(
            path.starts_with("rust-candidate/upstream/cs-demo-manager/src/ui/icons/"),
            "unexpected path prefix: {path}"
        );
        assert!(path.ends_with(".tsx"), "unexpected extension: {path}");
        assert!(
            is_known_source_path(path),
            "manifest path missing from registry: {path}"
        );
    }
}

#[test]
fn registry_bijects_manifest_113_of_113() {
    assert_eq!(GENERAL_ICONS.len(), 65);
    assert_eq!(WEAPON_ICONS.len(), 47);
    assert_eq!(ALL_ICONS.len(), 112);
    assert_eq!(COMPOSITE_COMPONENTS.len(), 1);
    assert_eq!(ALL_ICONS.len() + COMPOSITE_COMPONENTS.len(), 113);

    let manifest_set: BTreeSet<&str> = PORTED_SOURCE_FILES.iter().copied().collect();
    let mut registry_set: BTreeSet<&str> = BTreeSet::new();

    for icon in ALL_ICONS {
        assert!(
            registry_set.insert(icon.source_path),
            "duplicate icon source_path: {}",
            icon.source_path
        );
    }
    for comp in COMPOSITE_COMPONENTS {
        assert!(
            registry_set.insert(comp.source_path),
            "duplicate composite source_path: {}",
            comp.source_path
        );
    }

    assert_eq!(manifest_set, registry_set, "manifest and registry diverged");
}

#[test]
fn every_svg_icon_descriptor_and_render_is_non_empty_and_clean() {
    let mut seen_names = BTreeSet::new();
    let mut seen_components = BTreeSet::new();
    let forbidden_jsx_tokens = [
        "className=",
        "clipRule=",
        "fillRule=",
        "stopColor=",
        "stopOpacity=",
        "strokeLinecap=",
        "strokeLinejoin=",
        "strokeMiterlimit=",
        "strokeWidth=",
        "enableBackground=",
        "{...props}",
    ];

    for icon in ALL_ICONS {
        assert!(!icon.name.is_empty());
        assert!(!icon.component_name.is_empty());
        assert!(!icon.view_box.is_empty());
        assert!(icon.element_count() > 0, "icon {} has no SVG nodes", icon.name);
        assert!(
            seen_names.insert(icon.name),
            "duplicate icon name: {}",
            icon.name
        );
        assert!(
            seen_components.insert(icon.component_name),
            "duplicate component name: {}",
            icon.component_name
        );

        let svg = icon.render_svg(&SvgProps::default());
        assert!(svg.starts_with("<svg "), "bad SVG start for {}", icon.name);
        assert!(svg.ends_with("</svg>"), "bad SVG end for {}", icon.name);
        assert!(
            svg.contains(&format!("viewBox=\"{}\"", icon.view_box)),
            "missing viewBox in rendered SVG for {}",
            icon.name
        );
        for token in forbidden_jsx_tokens {
            assert!(
                !svg.contains(token),
                "unconverted JSX token {token} found in {}",
                icon.name
            );
        }
    }
}

#[test]
fn lookups_cover_names_components_weapons_paths_and_errors() {
    let airborne = lookup_icon("airborne-kill-icon").expect("airborne-kill-icon missing");
    assert_eq!(airborne.component_name, "AirborneKillIcon");
    assert_eq!(airborne.view_box, "0 0 32.074 32.074");
    assert!(airborne.accepts_ref_prop);
    assert!(airborne.accepts_spread_props);

    let sound_cross = lookup_icon("SoundCross").expect("SoundCross missing");
    assert_eq!(sound_cross.name, "sound-cross");
    assert_eq!(sound_cross.view_box, "0 0 576 512");

    let ak47 = lookup_weapon_icon("ak47").expect("ak47 weapon icon missing");
    assert_eq!(ak47.name, "weapons/ak47-icon");
    assert_eq!(ak47.component_name, "AK47Icon");
    assert_eq!(ak47.category, IconCategory::Weapon);

    let zeus = lookup_icon("weapons/zeus-icon").expect("weapons/zeus-icon missing");
    assert_eq!(zeus.component_name, "ZeusIcon");

    let by_path = lookup_icon_by_source_path(
        "rust-candidate/upstream/cs-demo-manager/src/ui/icons/weapons/awp-icon.tsx",
    )
    .expect("awp path lookup missing");
    assert_eq!(by_path.component_name, "AWPIcon");

    assert!(lookup_icon("does-not-exist-icon").is_none());
    assert!(lookup_weapon_icon("airborne-kill-icon").is_none());
    assert!(matches!(
        render_icon_svg("missing-icon", &SvgProps::default()),
        Err(SvgIconError::UnknownIcon(name)) if name == "missing-icon"
    ));

    assert_eq!(icons_by_category(IconCategory::General).len(), 65);
    assert_eq!(icons_by_category(IconCategory::Weapon).len(), 47);
    assert_eq!(icons_by_category(IconCategory::Composite).len(), 0);
}

#[test]
fn prop_contracts_match_upstream_tsx_signatures() {
    let armor_svg = render_icon_svg("armor-icon", &SvgProps::with_size(24)).unwrap();
    assert!(armor_svg.contains("width=\"24\""));
    assert!(armor_svg.contains("height=\"24\""));

    let helmet_svg = render_icon_svg("armor-with-helmet-icon", &SvgProps::with_size(32)).unwrap();
    assert!(helmet_svg.contains("width=\"32\""));
    assert!(helmet_svg.contains("height=\"32\""));

    let bomb_svg = render_icon_svg("weapons/bomb-icon", &SvgProps::with_size(16)).unwrap();
    assert!(bomb_svg.contains("width=\"16\""));
    assert!(bomb_svg.contains("height=\"16\""));

    let db_search = lookup_icon("database-search-icon").unwrap();
    assert!(!db_search.accepts_spread_props);
    assert!(!db_search.accepts_ref_prop);
    assert!(!db_search.accepts_size_prop);
    let db_svg = db_search.render_svg(&SvgProps::with_class("ignored-class"));
    assert!(!db_svg.contains("ignored-class"));

    let mut custom = SvgProps::with_class("h-4 w-4");
    custom.title = Some("Kill <Airborne>".to_owned());
    custom
        .extra_attrs
        .insert("aria-hidden".to_owned(), "true".to_owned());
    let airborne_svg = render_icon_svg("AirborneKillIcon", &custom).unwrap();
    assert!(airborne_svg.contains("class=\"h-4 w-4\""));
    assert!(airborne_svg.contains("aria-hidden=\"true\""));
    assert!(airborne_svg.contains("<title>Kill &lt;Airborne&gt;</title>"));
}

#[test]
fn special_gradients_clips_and_transforms_are_preserved() {
    let smoke = lookup_icon("through-smoke-kill-icon").unwrap();
    let smoke_svg = smoke.render_svg(&SvgProps::default());
    assert!(smoke_svg.contains("<linearGradient id=\"gradientId\""));
    assert!(smoke_svg.contains("style=\"stop-color: currentColor\""));
    assert!(smoke_svg.contains("style=\"stop-color: currentColor; stop-opacity: 0\""));
    assert!(smoke_svg.contains("opacity=\"0.5\""));
    assert!(smoke_svg.contains("transform=\"matrix("));

    let terrorist = lookup_icon("terrorist-icon").unwrap();
    let terrorist_svg = terrorist.render_svg(&SvgProps::default());
    assert!(terrorist_svg.contains("<radialGradient id=\"a\""));
    assert!(terrorist_svg.contains("stop-color=\"#ccb97e\""));
    assert!(terrorist_svg.contains("fill=\"url(#a)\""));

    let corrupted = lookup_icon("file-corrupted-icon").unwrap();
    let corrupted_svg = corrupted.render_svg(&SvgProps::default());
    assert!(corrupted_svg.contains("clip-rule=\"evenodd\""));
    assert!(corrupted_svg.contains("fill-rule=\"evenodd\""));

    let world = lookup_icon("weapons/world-icon").unwrap();
    assert!(world.path_count() >= 1);
    assert!(world.element_count() >= 2);
}

#[test]
fn round_end_reason_icon_covers_all_21_enum_variants() {
    assert_eq!(ROUND_END_REASON_ICON_COMPONENT.delegated_icons.len(), 5);
    assert_eq!(get_team_color(TeamNumber::Ct), "#378ef0");
    assert_eq!(get_team_color(TeamNumber::T), "#f29423");
    assert_eq!(get_team_color(TeamNumber::Spectator), "#f29423");
    assert_eq!(get_team_color(TeamNumber::Unassigned), "#f29423");

    for &reason in RoundEndReason::ALL {
        let expected = match reason {
            RoundEndReason::TargetBombed => Some("explosion-icon"),
            RoundEndReason::BombDefused => Some("weapons/defuser-icon"),
            RoundEndReason::CtWin
            | RoundEndReason::TerroristWin
            | RoundEndReason::TerroristsStopped
            | RoundEndReason::TerroristsEscaped => Some("elimination-icon"),
            RoundEndReason::TargetSaved => Some("clock-icon"),
            RoundEndReason::CounterTerroristsSurrender | RoundEndReason::TerroristsSurrender => {
                Some("flag-icon")
            }
            _ => None,
        };
        let actual = get_round_end_reason_icon(reason).map(|icon| icon.name);
        assert_eq!(actual, expected, "mismatch for {reason:?}");
    }

    let ct_defuse = render_round_end_reason_icon(&RoundIconInput {
        end_reason: RoundEndReason::BombDefused,
        winner_side: TeamNumber::Ct,
    });
    assert_eq!(ct_defuse.wrapper_class, "w-20");
    assert_eq!(ct_defuse.color, "#378ef0");
    let html = ct_defuse.to_html_snippet();
    assert!(html.starts_with("<div class=\"w-20\" style=\"color: #378ef0;\"><svg "));
    assert!(html.ends_with("</svg></div>"));

    let draw = render_round_end_reason_icon(&RoundIconInput {
        end_reason: RoundEndReason::Draw,
        winner_side: TeamNumber::T,
    });
    assert_eq!(draw.to_html_snippet(), "<div class=\"w-20\" style=\"color: #f29423;\"></div>");
}

#[test]
fn registry_snapshot_and_manifest_json_are_consistent() {
    let snapshot = registry_snapshot();
    assert_eq!(snapshot.svg_icon_count, 112);
    assert_eq!(snapshot.general_icon_count, 65);
    assert_eq!(snapshot.weapon_icon_count, 47);
    assert_eq!(snapshot.composite_count, 1);
    assert_eq!(snapshot.total_source_files, 113);

    let json = registry_manifest_json();
    assert_eq!(json["shard"], "ui_rest_part_8");
    assert_eq!(json["icons"].as_array().unwrap().len(), 112);
    assert_eq!(json["composites"].as_array().unwrap().len(), 1);
    assert_eq!(json["total_source_files"], 113);
}
