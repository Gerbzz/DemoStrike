//! Single-player analytics query builders, mappers, and composite loaders (19 upstream files).

pub mod composite;
pub mod queries;

pub use composite::{
    LastPlayerData, SprayAnalysisMatch, SprayKill, SprayShot, build_fetch_player_row_query,
    build_fetch_player_sprays_queries, build_last_player_data_queries, build_player_maps_stats_queries,
    build_player_round_count_stats_query, build_player_utility_stats_queries, fetch_last_player_data,
    fetch_player, fetch_player_maps_stats, fetch_player_profile, fetch_player_round_count_stats,
    fetch_player_sprays_input, fetch_player_utility_stats, group_spray_rows_by_match, merge_player_maps_stats,
};
pub use queries::{
    PlayerMatchCountStats, build_collateral_kill_count_per_steam_id_query,
    build_fetch_player_charts_data_query, build_fetch_player_clutches_query,
    build_fetch_player_collateral_kill_count_query, build_fetch_player_competitive_rank_history_query,
    build_fetch_player_last_competitive_rank_query, build_fetch_player_last_matches_query,
    build_fetch_player_last_premier_rank_query, build_fetch_player_match_count_queries,
    build_fetch_player_opening_duels_stats_query, build_fetch_player_premier_rank_history_query,
    build_match_checksums_with_player_query, build_player_enemies_rank_in_matches_query,
    fetch_collateral_kill_count_per_steam_id, fetch_player_charts_data, fetch_player_clutches,
    fetch_player_collateral_kill_count, fetch_player_competitive_rank_history,
    fetch_player_enemy_count_per_rank, fetch_player_last_competitive_rank, fetch_player_last_matches,
    fetch_player_last_premier_rank, fetch_player_match_count_stats, fetch_player_opening_duels_stats,
    fetch_player_premier_rank_history, map_collateral_kill_count_per_steam_id,
    map_competitive_rank_history, map_opening_duels_stats, row_to_clutch, row_to_last_match,
    row_to_player_charts_data, row_to_premier_rank_history, tally_enemy_count_per_rank,
};
