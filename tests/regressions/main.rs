//! Regression evals: one module per fixed bug, named `<issue-id>_<slug>`.
//! Register new modules below, keeping them sorted. See README.md.

mod q0003_contract_rejects_mismatched_channels;
mod q0008_schedule_uses_local_offset;
mod q0009_ui_never_blocks_on_worker;
mod q0010_launch_opens_settings;
mod q0011_second_launch_focuses_window;
mod q0012_reset_applies_identity;
mod q0013_preset_label_matches_tone;
mod q0014_active_chip_unique;
mod q0015_schedule_line;
mod q0016_rejected_ramp_degrades_to_strongest_accepted;
mod q0017_limited_state_and_unlock_intent;
mod q0018_every_error_has_a_message;
mod q0021_label_uses_target_when_limited;
mod q0022_only_active_chip_uses_accent;
mod q0023_soft_preset_is_visible_and_accepted;
mod q0025_sec_unlock_system_path;
mod q0026_sec_unlock_checks_exit_code;
mod q0027_sec_monitor_enum_safety_guard;
mod q0028_sec_wayland_temp_unpredictable;
mod q0029_sec_config_rejects_oversized;
mod q0030_sec_config_save_no_predictable_tmp;
mod q0031_sec_config_schema_and_entry_cap;
mod q0032_sec_brightness_floor;
mod q0033_sec_tone_interpolate_nan;
mod q0034_sec_panic_shutdown_wakes;
mod q0035_sec_focus_rate_limit;
mod q0036_sec_single_instance_scoped;
mod q0037_sec_cli_strict_and_reset_guard;
mod q0038_sec_deny_policy_allows_reviewed;
mod t0000_restore_after_failed_apply;
mod t0001_max_display_id;
mod t0002_clock_overflow;
