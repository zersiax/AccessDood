use super::*;

#[test]
fn subtitle_toggle_handles_held_keys_and_taps_between_presents() {
    let mut speech = SubtitleSpeechState::new();
    assert!(speech.enabled);
    assert_eq!(
        speech.poll_toggle(0x8001),
        Some("Voiced subtitle narration off. Unvoiced dialogue is always read.")
    );
    assert_eq!(speech.poll_toggle(0x8000), None);
    assert_eq!(speech.poll_toggle(0x8001), None);
    assert!(!speech.enabled);
    assert_eq!(speech.poll_toggle(0), None);
    // A complete tap between frames still toggles exactly once.
    assert_eq!(
        speech.poll_toggle(1),
        Some("Voiced subtitle narration on. Unvoiced dialogue is always read.")
    );
    assert_eq!(speech.poll_toggle(0), None);
    // The physical down edge works even if the low bit was consumed.
    assert_eq!(
        speech.poll_toggle(0x8000),
        Some("Voiced subtitle narration off. Unvoiced dialogue is always read.")
    );
}

#[test]
fn subtitle_toggle_discards_pending_lines_in_both_directions() {
    let mut speech = SubtitleSpeechState::new();
    speech.pending = Some(("Queued before muting.".to_string(), true));
    speech.poll_toggle(1);
    assert!(speech.take().is_none());
    speech.pending = Some(("Captured while muted.".to_string(), true));
    speech.poll_toggle(1);
    assert!(speech.take().is_none());
    speech.pending = Some(("A new subtitle after enabling.".to_string(), true));
    assert_eq!(
        speech.take(),
        Some(("A new subtitle after enabling.".to_string(), true, true))
    );
    assert!(speech.take().is_none());
}

#[test]
fn subtitle_muting_keeps_dialogue_generations_current_without_replay() {
    let mut speech = SubtitleSpeechState::new();
    let mut dialogue = ActiveDialogueState::empty();
    speech.poll_toggle(1);
    update_active_dialogue_state(
        &mut dialogue,
        0x10000,
        10,
        rows([
            "A runtime subtitle captured while narration is muted.",
            "",
            "",
        ]),
    );
    speech.pending = take_stable_dialogue_announcement(&mut dialogue, 28).map(|text| (text, true));
    assert_eq!(
        speech.take(),
        Some((
            "A runtime subtitle captured while narration is muted.".to_string(),
            false,
            true
        ))
    );
    speech.poll_toggle(1);
    assert!(take_stable_dialogue_announcement(&mut dialogue, 100).is_none());
    update_active_dialogue_state(
        &mut dialogue,
        0x10000,
        110,
        rows([
            "Another fresh subtitle arrives after narration is enabled.",
            "",
            "",
        ]),
    );
    speech.pending = take_stable_dialogue_announcement(&mut dialogue, 128).map(|text| (text, true));
    assert_eq!(
        speech.take(),
        Some((
            "Another fresh subtitle arrives after narration is enabled.".to_string(),
            true,
            true
        ))
    );
}

#[test]
fn subtitle_toggle_preserves_unvoiced_lines_and_mixed_dialogue() {
    let mut speech = SubtitleSpeechState::new();
    speech.pending = Some(("Unvoiced line queued before F6.".to_string(), false));
    speech.poll_toggle(1);
    assert_eq!(
        speech.take(),
        Some(("Unvoiced line queued before F6.".to_string(), true, false))
    );
    for (text, voiced) in [
        ("Voiced line.", true),
        ("Unvoiced line.", false),
        ("Unknown line.", false),
    ] {
        speech.pending = Some((text.to_string(), voiced));
        assert_eq!(speech.take(), Some((text.to_string(), !voiced, voiced)));
    }
    speech.pending = Some(("Unvoiced line queued before enabling.".to_string(), false));
    speech.poll_toggle(1);
    assert_eq!(
        speech.take(),
        Some((
            "Unvoiced line queued before enabling.".to_string(),
            true,
            false
        ))
    );
}

#[test]
fn subtitle_voice_index_distinguishes_real_voiced_and_unvoiced_dialogue() {
    assert_eq!(
        dialogue_voice_ids(
            "Of course. They need to be finished off. As a demon, it's the polite thing to do."
        ),
        &[200125]
    );
    assert!(dialogue_voice_ids(
        "This is the Netherworld Hospital. When you're injured, come here to treat your wounds."
    )
    .is_empty());
    assert!(dialogue_voice_ids("There are mountains of requests!").is_empty());
    // Lines with a screen shake, a sound effect or an awkward clip number.
    assert_eq!(
        dialogue_voice_ids("That's unreasonable. I'm outta here."),
        &[100037]
    );
    assert_eq!(
        dialogue_voice_ids("Hmmm...so the Demon General, huh? Heh, sounds fun."),
        &[200055]
    );
    let voiced = dialogue_index().voiced.len();
    assert!(voiced > 30_000, "only {voiced} voiced messages");
    // These play silence or a short reaction, so nobody speaks the words.
    for message in [
        "Killia, you've won. I shall excuse them from being re-educated.",
        "I can't wait to see the despair on all the students' faces when they find out",
        "Can we just start the tests already?",
        "Bring it on!",
    ] {
        assert!(dialogue_voice_ids(message).is_empty(), "{message}");
    }
    assert!(dialogue_voice_ids("Unknown dynamically generated dialogue.").is_empty());
}

#[test]
fn subtitle_voice_reader_requires_matching_loaded_audio_and_audible_volume() {
    let mut controller = vec![0u8; 0x40];
    let mut entry = vec![0u8; 0x20];
    controller[..4].copy_from_slice(&1.0f32.to_le_bytes());
    controller[8..16].copy_from_slice(&(entry.as_ptr() as usize).to_le_bytes());
    controller[0x28..0x2c].copy_from_slice(&2i32.to_le_bytes());
    entry[..8].copy_from_slice(&0x10000usize.to_le_bytes());
    entry[8..16].copy_from_slice(&0x20000usize.to_le_bytes());
    entry[0x10..0x14].copy_from_slice(&200125u32.to_le_bytes());
    let address = controller.as_ptr() as usize;
    unsafe {
        assert!(dialogue_voice_matches_controller(address, &[200125]));
        assert!(!dialogue_voice_matches_controller(address, &[200126]));
        assert!(!dialogue_voice_matches_controller(address, &[]));
        controller[..4].copy_from_slice(&0.0f32.to_le_bytes());
        assert!(!dialogue_voice_matches_controller(address, &[200125]));
        controller[..4].copy_from_slice(&1.0f32.to_le_bytes());
        controller[0x28..0x2c].fill(0);
        assert!(!dialogue_voice_matches_controller(address, &[200125]));
        controller[0x28..0x2c].copy_from_slice(&2i32.to_le_bytes());
        entry[8..16].fill(0);
        assert!(!dialogue_voice_matches_controller(address, &[200125]));
        // Still loading: it is about to play, unless it is another line's clip.
        controller[0x28..0x2c].copy_from_slice(&1i32.to_le_bytes());
        assert!(dialogue_voice_matches_controller(address, &[200125]));
        assert!(!dialogue_voice_matches_controller(address, &[200126]));
        controller[8..16].fill(0);
        assert!(!dialogue_voice_matches_controller(address, &[200125]));
    }
}

fn input_mask(name: &str) -> u64 {
    let index = INPUT_WATCH_KEYS
        .iter()
        .position(|(_, candidate)| *candidate == name)
        .expect("input key must exist");
    1u64 << index
}

#[test]
fn input_edges_keep_a_tap_that_completed_between_presents() {
    let up = input_mask("Up");
    assert_eq!(input_edges_from_async_state(0, 0, up), (up, 0));
    assert_eq!(input_edges_from_async_state(0, up, up), (up, 0));
    assert_eq!(input_edges_from_async_state(up, 0, 0), (0, up));
}

#[test]
fn hooked_menu_selection_changes_are_direction_symmetric() {
    assert!(menu_selection_changed(1, 2));
    assert!(menu_selection_changed(2, 1));
    assert!(!menu_selection_changed(1, 1));
    assert!(!menu_selection_changed(i32::MIN, 0));
}

#[test]
fn recruiter_memory_diff_prioritizes_indices_and_tracks_chunks_and_pointers() {
    let mut previous = vec![0u8; RECRUITER_UI_SNAPSHOT_CHUNK_SIZE * 2];
    let mut current = previous.clone();
    previous[0x20..0x24].copy_from_slice(&1i32.to_le_bytes());
    current[0x20..0x24].copy_from_slice(&2i32.to_le_bytes());
    previous[0x24..0x28].copy_from_slice(&100i32.to_le_bytes());
    current[0x24..0x28].copy_from_slice(&105i32.to_le_bytes());
    previous[0x28..0x2C].copy_from_slice(&50_000i32.to_le_bytes());
    current[0x28..0x2C].copy_from_slice(&(-50_000i32).to_le_bytes());
    previous[0x1008..0x1010].copy_from_slice(&0x0000_0123_4567_8000u64.to_le_bytes());
    current[0x1008..0x1010].copy_from_slice(&0x0000_0123_4567_9000u64.to_le_bytes());

    let diff = diff_recruiter_ui_memory(&previous, &current);

    assert_eq!(diff.changed_words, 4);
    assert_eq!(diff.changed_chunks, vec![0, 0x1000]);
    assert_eq!(
        diff.word_diffs
            .iter()
            .map(|diff| (diff.offset, diff.score))
            .collect::<Vec<_>>(),
        vec![(0x20, 0), (0x24, 1), (0x28, 4), (0x1008, 4)]
    );
    assert_eq!(
        diff.pointer_diffs,
        vec![RecruiterUiPointerDiff {
            offset: 0x1008,
            old: 0x0000_0123_4567_8000,
            new: 0x0000_0123_4567_9000,
        }]
    );
}

#[test]
fn recruiter_pointer_filter_accepts_aligned_user_addresses_only() {
    assert!(recruiter_ui_pointer_like(0x0000_0234_8CEE_3B00));
    assert!(!recruiter_ui_pointer_like(0));
    assert!(!recruiter_ui_pointer_like(0xFFF8));
    assert!(!recruiter_ui_pointer_like(0xFFFF_3CB0));
    assert!(!recruiter_ui_pointer_like(0x0000_0234_8CEE_3B01));
    assert!(!recruiter_ui_pointer_like(0xFFFF_8000_0000_0000));
}

#[test]
fn recruiter_ascii_summary_reports_snapshot_relative_offsets() {
    let bytes = b"\0\0  Hire Character  \0\x01Capability\0abc\0";
    let summary = summarize_snapshot_ascii(bytes, 0x3000, 4, 64);
    assert!(summary.contains("Hire Character"));
    assert!(summary.contains("Capability"));
    assert!(summary.contains("+0x3004"));
    assert!(summary.contains("+0x3016"));
    assert!(!summary.contains("abc"));
}

#[test]
fn recruiter_workflow_pages_match_the_runtime_sequence() {
    let common = [(-1, 0), (0, 1), (1, 2), (2, 3), (3, 4)];
    let non_mage = [(4, 6), (6, 7), (7, 8), (8, 9)];
    let mage = [(4, 5), (5, 6), (6, 7), (7, 8), (8, 9)];
    assert!(common
        .into_iter()
        .chain(non_mage)
        .all(|(page, next)| recruiter_page_transition_is_valid(page, next)));
    assert!(common
        .into_iter()
        .chain(mage)
        .all(|(page, next)| recruiter_page_transition_is_valid(page, next)));
    assert!(!recruiter_page_transition_is_valid(4, 7));
    assert!(!recruiter_page_transition_is_valid(5, 7));
}

#[test]
fn facility_context_routing_honors_live_settings_and_explicit_hub_selection() {
    assert!(!facility_context_blocks_hub_activation(
        FACILITY_NONE,
        false,
        false
    ));
    assert!(!facility_context_blocks_hub_activation(
        FACILITY_SETTINGS,
        false,
        false
    ));
    assert!(facility_context_blocks_hub_activation(
        FACILITY_SETTINGS,
        true,
        false
    ));
    assert!(facility_context_blocks_hub_activation(
        FACILITY_SETTINGS,
        true,
        true
    ));
    assert!(facility_context_blocks_hub_activation(
        FACILITY_SHOP,
        false,
        false
    ));
    assert!(facility_context_blocks_hub_activation(
        FACILITY_QUEST,
        false,
        false
    ));
    assert!(!facility_context_blocks_hub_activation(
        FACILITY_QUEST,
        false,
        true
    ));
    assert!(!facility_context_blocks_hub_activation(
        FACILITY_HOSPITAL,
        false,
        true
    ));
    assert!(facility_context_blocks_hub_activation(
        FACILITY_INNOCENT_SHOP,
        false,
        false
    ));
    assert!(!facility_context_blocks_hub_activation(
        FACILITY_INNOCENT_SHOP,
        false,
        true
    ));
    assert!(facility_context_blocks_hub_activation(
        FACILITY_SKILL_SHOP,
        false,
        false
    ));
    assert!(!facility_context_blocks_hub_activation(
        FACILITY_SKILL_SHOP,
        false,
        true
    ));
}

#[test]
fn hub_query_ui_ownership_uses_live_callbacks_not_retained_objects() {
    assert!(!ui_owner_heartbeat_is_current(100, 0));
    assert!(ui_owner_heartbeat_is_current(100, 100));
    assert!(ui_owner_heartbeat_is_current(100, 99));
    assert!(!ui_owner_heartbeat_is_current(100, 98));
    assert!(!ui_owner_heartbeat_is_current(100, 101));

    assert_eq!(
        hub_query_ui_owner_from_heartbeats(100, 99, -1, 99),
        Some(HubQueryUiOwner::Settings)
    );
    assert_eq!(
        hub_query_ui_owner_from_heartbeats(100, 99, 4, 99),
        Some(HubQueryUiOwner::Settings)
    );
    assert_eq!(
        hub_query_ui_owner_from_heartbeats(100, 99, SETTINGS_INACTIVE_STATE, 99),
        Some(HubQueryUiOwner::MainMenu)
    );
    assert_eq!(hub_query_ui_owner_from_heartbeats(100, 98, -1, 98), None);
}

#[test]
fn recruiter_prompt_is_spoken_once_then_only_the_changed_value() {
    let personality = RecruiterSpeechSnapshot {
        root: 0x20000,
        page: 5,
        selected: 0,
        message: "Personality, Airheaded.".to_string(),
    };
    let naive = RecruiterSpeechSnapshot {
        selected: 1,
        message: "Personality, Naive.".to_string(),
        ..personality.clone()
    };
    assert_eq!(
        recruiter_speech_message(None, &personality),
        "Personality, Airheaded."
    );
    assert_eq!(
        recruiter_speech_message(Some(&personality), &naive),
        "Naive."
    );

    let element = RecruiterSpeechSnapshot {
        page: 5,
        selected: 0,
        message: "Element, Fire.".to_string(),
        ..naive.clone()
    };
    assert_eq!(
        recruiter_speech_message(Some(&naive), &element),
        "Element, Fire."
    );

    let no = RecruiterSpeechSnapshot {
        page: 8,
        selected: 0,
        message: "Confirm recruitment for Plenair. No.".to_string(),
        ..element.clone()
    };
    let yes = RecruiterSpeechSnapshot {
        selected: 1,
        message: "Confirm recruitment for Plenair. Yes.".to_string(),
        ..no.clone()
    };
    assert_eq!(recruiter_speech_message(Some(&no), &yes), "Yes.");
}

#[test]
fn recruiter_generated_class_titles_resolve_captured_ids() {
    assert_eq!(recruiter_class_title(99), Some("Fighter"));
    assert_eq!(recruiter_class_title(135), Some("Heretic"));
    assert_eq!(recruiter_class_title(153), Some("Maid"));
    assert_eq!(recruiter_class_title(309), Some("Pvt. Prinny"));
}

#[test]
fn recruiter_generated_class_details_match_renderer_fields() {
    assert_eq!(
        game_database().class_titles.len(),
        game_database().class_details.len()
    );
    let fighter = recruiter_class_detail(99).expect("Fighter details should exist");
    assert_eq!(
        fighter.description,
        "A warrior with an indomitable attitude. Shows his strength when he's in danger."
    );
    assert_eq!(fighter.base_stats, [29, 6, 15, 15, 6, 9, 13, 8]);
    assert_eq!(fighter.stat_aptitudes, [115, 70, 115, 115, 70, 90, 100, 80]);
    assert_eq!(
        fighter.weapon_masteries,
        [10, 15, 15, 10, 3, 15, 2, 0, 0, 11]
    );
    assert_eq!(fighter.elemental_resistances, [0, 0, -50, 0]);
    assert_eq!(
        fighter.weapon_resistances,
        [-20, 20, 20, 0, -10, 20, -40, 20]
    );
    assert_eq!(
        (
            fighter.move_range,
            fighter.jump,
            fighter.attack_range,
            fighter.throw_range,
            fighter.counters,
            fighter.critical,
            fighter.monster,
        ),
        (4, 20, 1, 5, 2, 5, false)
    );

    let prinny = recruiter_class_detail(309).expect("Prinny details should exist");
    assert!(prinny.monster);
    assert_eq!(&prinny.weapon_masteries[7..=9], &[20, 20, 10]);
}

#[test]
fn recruiter_class_detail_speaks_every_visible_sheet_group() {
    let fighter =
        recruiter_class_detail_message_for_id(99).expect("Fighter message should resolve");
    assert!(fighter.starts_with(
        "Fighter. A warrior with an indomitable attitude. Shows his strength when he's in danger."
    ));
    assert!(
        fighter.contains("Base stats: HP 29, SP 6, ATK 15, DEF 15, INT 6, RES 9, HIT 13, SPD 8.")
    );
    assert!(fighter.contains(
        "Movement and combat: Move 4, Jump 20, Range 1, Throw 5, Counters 2, Critical 5 percent."
    ));
    assert!(fighter.contains(
        "Element resistances: Fire 0 percent, Ice minus 50 percent, Wind 0 percent, Star 0 percent."
    ));
    assert!(fighter.ends_with(
        "Weapon masteries: Fist C, Sword B, Spear B, Bow C, Gun E, Axe B, Staff E, Armor C."
    ));

    let prinny = recruiter_class_detail_message_for_id(309).expect("Prinny message should resolve");
    assert!(prinny.ends_with("Weapon masteries: ATK Monster A, INT Monster A, Armor C."));
}

#[test]
fn recruiter_mastery_grades_follow_the_renderer_thresholds() {
    assert_eq!(recruiter_weapon_mastery_grade(0), "none");
    assert_eq!(recruiter_weapon_mastery_grade(3), "E");
    assert_eq!(recruiter_weapon_mastery_grade(5), "D");
    assert_eq!(recruiter_weapon_mastery_grade(10), "C");
    assert_eq!(recruiter_weapon_mastery_grade(15), "B");
    assert_eq!(recruiter_weapon_mastery_grade(20), "A");
    assert_eq!(recruiter_weapon_mastery_grade(25), "S");
    assert_eq!(recruiter_weapon_mastery_grade(100), "S");
    assert_eq!(recruiter_spoken_percent(-50), "minus 50 percent");
}

#[test]
fn live_weapon_mastery_progress_matches_the_status_renderer() {
    assert_eq!(character_weapon_mastery_progress(0, 0), Some((0, 1_500)));
    assert_eq!(
        character_weapon_mastery_progress(3_750, 2),
        Some((450, 2_100))
    );
    assert_eq!(
        character_weapon_mastery_progress(6_000, 3),
        Some((600, 2_400))
    );
    assert_eq!(
        character_weapon_mastery_progress(1_635_000, 100),
        Some((0, 31_500))
    );
    assert_eq!(character_weapon_mastery_progress(0, 101), None);
    assert_eq!(character_weapon_mastery_progress(-1, 0), None);
    assert_eq!(character_weapon_mastery_progress(0, 2), None);
    assert_eq!(character_weapon_mastery_progress(0, 102), None);
}

#[test]
fn recruiter_packed_class_and_color_match_the_capture() {
    assert_eq!(recruiter_packed_class_id(393_351), 135);
    assert_eq!(recruiter_packed_color_selection(393_351), Some(0));
    assert_eq!(recruiter_packed_class_id(458_887), 135);
    assert_eq!(recruiter_packed_color_selection(458_887), Some(1));
    assert_eq!(recruiter_packed_color_selection(65_671), None);
}

#[test]
fn recruiter_static_list_labels_match_game_order() {
    assert_eq!(recruiter_capability_label(0), Some("Good-for-nothing"));
    assert_eq!(recruiter_capability_label(5), Some("Genius"));
    assert_eq!(
        (0..6)
            .filter_map(recruiter_capability_bonus_points)
            .collect::<Vec<_>>(),
        vec![-5, 1, 3, 6, 8, 10]
    );
    assert_eq!(recruiter_bonus_stat_label(0), Some("HP"));
    assert_eq!(recruiter_bonus_stat_label(7), Some("SPD"));
    assert_eq!(recruiter_color_label(0), Some("Normal Color"));
    assert_eq!(recruiter_color_label(3), Some("Extra Color 3"));
    assert_eq!(recruiter_element_label(0), Some("Fire"));
    assert_eq!(recruiter_element_label(1), Some("Wind"));
    assert_eq!(recruiter_element_label(2), Some("Ice"));
}

#[test]
fn recruiter_capability_explains_its_stat_effect_before_assignment() {
    assert_eq!(
        recruiter_capability_message(0).as_deref(),
        Some(
            "Capability, Good-for-nothing. 5 penalty points on the stat assignment screen; assigning them lowers the chosen base stats."
        )
    );
    assert_eq!(
        recruiter_capability_message(2).as_deref(),
        Some(
            "Capability, Average. 3 bonus points on the stat assignment screen; assigning them raises the chosen base stats."
        )
    );
    assert_eq!(
        recruiter_capability_message(1).as_deref(),
        Some(
            "Capability, Incompetent. 1 bonus point on the stat assignment screen; assigning it raises the chosen base stats."
        )
    );
}

#[test]
fn recruiter_stat_assignment_describes_live_bonus_mode() {
    assert_eq!(
        recruiter_stat_assignment_message("HP", 22, 2, 3).as_deref(),
        Some(
            "Stat assignment, HP. Current value, 22. 2 bonus points assigned. 3 bonus points remaining."
        )
    );
}

#[test]
fn recruiter_stat_assignment_describes_signed_penalty_mode() {
    assert_eq!(
        recruiter_stat_assignment_message("HP", 19, 0, -5).as_deref(),
        Some(
            "Stat assignment, HP. Current value, 19. 0 penalty points assigned. 5 penalty points remaining."
        )
    );
    assert_eq!(
        recruiter_stat_assignment_message("HP", 19, -1, -4).as_deref(),
        Some(
            "Stat assignment, HP. Current value, 19. 1 penalty point assigned. 4 penalty points remaining."
        )
    );
}

#[test]
fn recruiter_keyboard_labels_full_width_english_keys() {
    assert_eq!(recruiter_keyboard_spoken_character("ａ"), "Lowercase a");
    assert_eq!(recruiter_keyboard_spoken_character("Ｚ"), "Uppercase Z");
    assert_eq!(recruiter_keyboard_spoken_character("６"), "Number 6");
    assert_eq!(recruiter_keyboard_spoken_character("　"), "Space");
    assert_eq!(
        recruiter_keyboard_spoken_character("！"),
        "Exclamation mark"
    );
}

#[test]
fn recruiter_keyboard_shift_jis_width_distinguishes_grid_glyphs() {
    assert_eq!(shift_jis_character_width(b'A'), 1);
    assert_eq!(shift_jis_character_width(0x82), 2);
    assert_eq!(shift_jis_character_width(0xE0), 2);
    assert_eq!(shift_jis_character_width(0xA6), 1);
}

#[test]
fn hub_movement_profile_requires_perpendicular_second_axis() {
    assert!(hub_movement_masks_are_perpendicular(
        input_mask("D"),
        input_mask("S")
    ));
    assert!(hub_movement_masks_are_perpendicular(
        input_mask("Up"),
        input_mask("Left")
    ));
    assert!(!hub_movement_masks_are_perpendicular(
        input_mask("D"),
        input_mask("D")
    ));
    assert!(!hub_movement_masks_are_perpendicular(
        input_mask("D"),
        input_mask("A")
    ));
}

#[test]
fn hub_position_final_idle_uses_elapsed_time() {
    let mut profile = HubPositionProfile::armed(1);
    profile.phase = HubPositionProfilePhase::FinalIdle;
    profile.final_idle_started_at = Some(Instant::now() - HUB_POSITION_FINAL_IDLE_DURATION);

    let action = unsafe { advance_hub_position_profile(&mut profile, 2, 0) };
    assert!(action == HubPositionProfileAction::Finalize);
    assert!(profile.phase == HubPositionProfilePhase::Complete);
}

#[test]
fn hub_reservoir_sampling_always_selects_a_valid_slot() {
    for plausible_count in 1..1_000 {
        let slot = hub_reservoir_slot(0x1234, plausible_count);
        assert!(slot < plausible_count);
        assert_eq!(slot, hub_reservoir_slot(0x1234, plausible_count));
    }
}

#[test]
fn hub_scan_exclusions_detect_only_overlapping_ranges() {
    let exclusions = [HubScanExclusion {
        start: 100,
        end: 200,
    }];
    assert!(hub_scan_sample_is_excluded(90, 12, &exclusions));
    assert!(hub_scan_sample_is_excluded(150, 12, &exclusions));
    assert!(!hub_scan_sample_is_excluded(88, 12, &exclusions));
    assert!(!hub_scan_sample_is_excluded(200, 12, &exclusions));
}

fn rows(values: [&str; 3]) -> [String; 3] {
    values.map(str::to_string)
}

#[test]
fn normalizes_dialogue_control_codes() {
    assert_eq!(
        normalize_dialogue_message("press ;004; after ;900;"),
        "press K after movement controls"
    );
    assert_eq!(
        normalize_dialogue_message("press ;010;;011; to change the view"),
        "press camera controls to change the view"
    );
    assert_eq!(
        normalize_dialogue_message("This is the <c青>Netherworld Hospital</c>."),
        "This is the Netherworld Hospital."
    );
    assert_eq!(normalize_dialogue_message("Bonjour￥"), "Bonjour");
}

fn put_notice_test_row(snapshot: &mut [u8], layout: NoticeTextLayout, index: usize, text: &str) {
    let start = layout.row_base + index * layout.row_stride;
    snapshot[start..start + text.len()].copy_from_slice(text.as_bytes());
}

#[test]
fn standard_notice_layout_preserves_ordered_battle_results() {
    let layout = NOTICE_STANDARD_LAYOUT;
    let mut snapshot = vec![0u8; layout.snapshot_len];
    snapshot[layout.count_offset..layout.count_offset + 2].copy_from_slice(&3i16.to_le_bytes());
    put_notice_test_row(&mut snapshot, layout, 0, "Killia reached level 8!");
    put_notice_test_row(&mut snapshot, layout, 1, "Killia learned [Rising Dragon]!");
    put_notice_test_row(&mut snapshot, layout, 2, "Obtained 1,250 HL!");

    assert_eq!(
        extract_notice_message_from_snapshot(&snapshot, layout),
        Some((
            3,
            "Killia reached level 8! Killia learned [Rising Dragon]! Obtained 1,250 HL!"
                .to_string()
        ))
    );
}

#[test]
fn final_notice_materializer_preserves_direct_reward_row_order() {
    let mut snapshot = vec![0u8; NOTICE_ROW_STRIDE + NOTICE_ROW_TEXT_SIZE];
    let first = b"Common Orb obtained!";
    let second = b"Obtained 250 HL!";
    snapshot[..first.len()].copy_from_slice(first);
    snapshot[NOTICE_ROW_STRIDE..NOTICE_ROW_STRIDE + second.len()].copy_from_slice(second);

    let rows = extract_materialized_notice_rows_from_snapshot(&snapshot, 2).unwrap();
    assert_eq!(
        rows,
        vec![
            "Common Orb obtained!".to_string(),
            "Obtained 250 HL!".to_string()
        ]
    );
    assert_eq!(TEXT_QUEUE_OFFSET, 0x2B3F50);
}

fn put_battle_bonus_test_row(snapshot: &mut [u8], index: usize, reward_type: i32, amount: i32) {
    let row = index * BATTLE_BONUS_ROW_STRIDE;
    snapshot[row + BATTLE_BONUS_TYPE_OFFSET..row + BATTLE_BONUS_TYPE_OFFSET + 4]
        .copy_from_slice(&reward_type.to_le_bytes());
    snapshot[row + BATTLE_BONUS_AMOUNT_OFFSET..row + BATTLE_BONUS_AMOUNT_OFFSET + 4]
        .copy_from_slice(&amount.to_le_bytes());
}

#[test]
fn battle_bonus_commit_waits_for_the_award_boundary() {
    assert!(!battle_bonus_commit_ready(10, 1));
    assert!(!battle_bonus_commit_ready(1, 0));
    assert!(!battle_bonus_commit_ready(1, -1));
    assert!(battle_bonus_commit_ready(1, 1));
    assert!(battle_bonus_commit_ready(1, 2));
    assert!(battle_bonus_commit_ready(0, 1));
    assert!(battle_bonus_commit_ready(-1, 1));
}

#[test]
fn battle_bonus_list_preserves_bonus_order_and_all_award_types() {
    let mut snapshot = vec![0u8; BATTLE_BONUS_MAX_ROWS * BATTLE_BONUS_ROW_STRIDE];
    for index in 0..BATTLE_BONUS_MAX_ROWS {
        put_battle_bonus_test_row(&mut snapshot, index, 10, 0);
    }
    put_battle_bonus_test_row(&mut snapshot, 0, 1, 1_250);
    put_battle_bonus_test_row(&mut snapshot, 1, 0, 0);
    put_battle_bonus_test_row(&mut snapshot, 2, 2, 75);
    put_battle_bonus_test_row(&mut snapshot, 3, 3, 2);
    put_battle_bonus_test_row(&mut snapshot, 4, 4, 0);
    put_battle_bonus_test_row(&mut snapshot, 5, 9, 999);
    put_battle_bonus_test_row(&mut snapshot, 9, 1, 500);

    let awards = decode_battle_bonus_awards(&snapshot, 5);
    assert_eq!(
        awards,
        vec![
            BattleBonusAward {
                bonus: 0,
                kind: BattleBonusAwardKind::Hl(1_250),
            },
            BattleBonusAward {
                bonus: 1,
                kind: BattleBonusAwardKind::Item,
            },
            BattleBonusAward {
                bonus: 2,
                kind: BattleBonusAwardKind::Exp(75),
            },
            BattleBonusAward {
                bonus: 3,
                kind: BattleBonusAwardKind::ItemLevel(2),
            },
            BattleBonusAward {
                bonus: 4,
                kind: BattleBonusAwardKind::Item,
            },
        ]
    );
    assert_eq!(
        format_battle_bonus_rewards(&awards, |index| match index {
            1 => Some("Common Orb".to_string()),
            4 => Some("Netherworld Curry".to_string()),
            _ => None,
        })
        .as_deref(),
        Some(
            "Battle rewards. Bonus 0, 1250 HL. Bonus 1, Common Orb. Bonus 2, 75 EXP. Bonus 3, Item level plus 2. Bonus 4, Netherworld Curry."
        )
    );
    assert!(decode_battle_bonus_awards(&snapshot, -1).is_empty());
    assert_eq!(
        decode_battle_bonus_awards(&snapshot, 99)
            .last()
            .map(|award| award.bonus),
        Some(9)
    );
    assert_eq!(BATTLE_BONUS_SCREEN_INIT_OFFSET, 0x61_A1F0);
    assert_eq!(BATTLE_BONUS_COMMIT_OFFSET, 0x61_A5D0);
    assert_eq!(BATTLE_BONUS_DESTROY_HL_OFFSET, 0x6A38);
}

#[test]
fn battle_bonus_context_includes_rank_gauge_progress_and_destroy_bonus() {
    let rewards = "Battle rewards. Bonus 0, Sardine. Bonus 1, 25 HL. Bonus 2, 12 EXP.";
    assert_eq!(
        format_battle_bonus_list_context(
            rewards,
            Some(BattleBonusListDisplay {
                current_rank: 1,
                progress_within_rank: Some(55),
                destroy_bonus_hl: 335,
            })
        ),
        "Bonus List. Current Bonus 1. Bonus gauge 55 of 100 toward Bonus 2. Destroy Bonus, 335 HL. Prizes. Bonus 0, Sardine. Bonus 1, 25 HL. Bonus 2, 12 EXP."
    );
    assert_eq!(
        format_battle_bonus_list_context(
            rewards,
            Some(BattleBonusListDisplay {
                current_rank: 9,
                progress_within_rank: Some(12),
                destroy_bonus_hl: 335,
            })
        ),
        "Bonus List. Current Bonus 9. Maximum Bonus reached. Destroy Bonus, 335 HL. Prizes. Bonus 0, Sardine. Bonus 1, 25 HL. Bonus 2, 12 EXP."
    );
    assert_eq!(
        format_battle_bonus_list_context(rewards, None),
        "Bonus List prizes. Bonus 0, Sardine. Bonus 1, 25 HL. Bonus 2, 12 EXP."
    );
    assert_eq!(BATTLE_BONUS_LIST_PANEL_OFFSET, 0x7C48);
    assert_eq!(BATTLE_BONUS_LIST_CURRENT_RANK_OFFSET, 0x6A34);
    assert_eq!(BATTLE_BONUS_LIST_DESTROY_HL_OFFSET, 0x6A38);
    assert_eq!(BATTLE_BONUS_LIVE_RANK_OFFSET, 0x9060);
    assert_eq!(BATTLE_BONUS_LIVE_PROGRESS_OFFSET, 0x9064);
    assert_eq!(BATTLE_BONUS_DESTROY_HL_GLOBAL_OFFSET, 0x04FC_D528);
}

#[test]
fn battle_bonus_progress_requires_a_matching_rank_and_bounded_fraction() {
    assert_eq!(validated_battle_bonus_progress(1, 1, 55), Some(55));
    assert_eq!(validated_battle_bonus_progress(1, 2, 55), None);
    assert_eq!(validated_battle_bonus_progress(1, 1, -1), None);
    assert_eq!(validated_battle_bonus_progress(1, 1, 100), None);
}

#[test]
fn battle_bonus_screen_reads_visible_rows_top_to_bottom_and_destroy_bonus() {
    let awards = vec![
        BattleBonusAward {
            bonus: 0,
            kind: BattleBonusAwardKind::Item,
        },
        BattleBonusAward {
            bonus: 1,
            kind: BattleBonusAwardKind::Exp(6),
        },
        BattleBonusAward {
            bonus: 2,
            kind: BattleBonusAwardKind::Item,
        },
        BattleBonusAward {
            bonus: 3,
            kind: BattleBonusAwardKind::Hl(25),
        },
        BattleBonusAward {
            bonus: 4,
            kind: BattleBonusAwardKind::Hl(25),
        },
        BattleBonusAward {
            bonus: 5,
            kind: BattleBonusAwardKind::Item,
        },
        BattleBonusAward {
            bonus: 6,
            kind: BattleBonusAwardKind::Item,
        },
        BattleBonusAward {
            bonus: 7,
            kind: BattleBonusAwardKind::Exp(12),
        },
        BattleBonusAward {
            bonus: 8,
            kind: BattleBonusAwardKind::Item,
        },
        BattleBonusAward {
            bonus: 9,
            kind: BattleBonusAwardKind::Item,
        },
    ];
    let message = format_battle_bonus_screen(&awards, 2, 335, |index| match index {
        0 => Some("Pebble Axe".to_string()),
        2 => Some("Rusted Sword".to_string()),
        5 => Some("Nail Bat".to_string()),
        6 => Some("Rubber Gloves".to_string()),
        8 => Some("Common Orb".to_string()),
        9 => Some("Star".to_string()),
        _ => None,
    });
    assert_eq!(
        message.as_deref(),
        Some(
            "Stage clear. Bonus List. Bonuses 0 through 2 earned. Bonus 9, Star. Bonus 8, Common Orb. Bonus 7, 12 EXP. Bonus 6, Rubber Gloves. Bonus 5, Nail Bat. Bonus 4, 25 HL. Bonus 3, 25 HL. Bonus 2, Rusted Sword. Bonus 1, 6 EXP. Bonus 0, Pebble Axe. Destroy Bonus, 335 HL."
        )
    );
}

#[test]
fn battle_bonus_screen_waits_for_stable_data_and_resets_each_open() {
    let mut state = BattleBonusScreenSpeechState::default();
    assert!(!claim_battle_bonus_screen_speech(
        &mut state, 1, 0x20000, 100, 42
    ));
    assert!(!claim_battle_bonus_screen_speech(
        &mut state, 1, 0x20000, 100, 42
    ));
    assert!(!claim_battle_bonus_screen_speech(
        &mut state, 1, 0x20000, 101, 43
    ));
    assert!(claim_battle_bonus_screen_speech(
        &mut state, 1, 0x20000, 102, 43
    ));
    assert!(!claim_battle_bonus_screen_speech(
        &mut state, 1, 0x20000, 103, 43
    ));

    assert!(!claim_battle_bonus_screen_speech(
        &mut state, 2, 0x20000, 200, 43
    ));
    assert!(claim_battle_bonus_screen_speech(
        &mut state, 2, 0x20000, 201, 43
    ));
}

#[test]
fn battle_bonus_duplicate_guard_is_bounded_to_one_transition() {
    let previous = BattleBonusCaptureStamp {
        controller: 0x20000,
        frame: 100,
        message_hash: 42,
    };
    assert!(battle_bonus_capture_is_duplicate(
        Some(previous),
        0x20000,
        700,
        42
    ));
    assert!(!battle_bonus_capture_is_duplicate(
        Some(previous),
        0x20000,
        701,
        42
    ));
    assert!(!battle_bonus_capture_is_duplicate(
        Some(previous),
        0x30000,
        100,
        42
    ));
    assert!(!battle_bonus_capture_is_duplicate(
        Some(previous),
        0x20000,
        100,
        43
    ));
}

#[test]
fn rich_item_reward_names_are_restored_without_collapsing_duplicates() {
    let rows = vec![
        "Î´Î´ obtained!".to_string(),
        " obtained!".to_string(),
        "Obtained 500 HL!".to_string(),
    ];
    let labels = vec![
        Some("Slime Liver".to_string()),
        Some("Slime Liver".to_string()),
        None,
    ];
    assert_eq!(
        format_rich_item_obtained_rows(&rows, &labels),
        vec![
            "Slime Liver obtained!".to_string(),
            "Slime Liver obtained!".to_string(),
            "Obtained 500 HL!".to_string(),
        ]
    );
}

#[test]
fn notice_dedup_only_suppresses_immediate_cross_hook_echoes() {
    let queued = vec![PendingAutoSpeechMessage {
        source: NoticeSpeechSource::MaterializedRows,
        frame: 500,
        text: "Obtained 500 HL!".to_string(),
    }];
    assert!(is_cross_source_notice_duplicate(
        &queued,
        NoticeSpeechSource::NoticeObject,
        500,
        "Obtained 500 HL!"
    ));
    assert!(!is_cross_source_notice_duplicate(
        &queued,
        NoticeSpeechSource::MaterializedRows,
        500,
        "Obtained 500 HL!"
    ));
    assert!(!is_cross_source_notice_duplicate(
        &queued,
        NoticeSpeechSource::NoticeObject,
        502,
        "Obtained 500 HL!"
    ));
}

#[test]
fn skill_learn_notice_uses_authoritative_character_and_skill_records() {
    let event = SkillLearnEvent {
        frame: 140_460,
        learner: "Seraphina".to_string(),
        skill: "Tri-Burst".to_string(),
    };
    assert_eq!(
        format_skill_learn_notice("δδδδδ Dominic learned!", Some(&event), &[]),
        "Seraphina learned Tri-Burst."
    );
    assert_eq!(
        format_skill_learn_notice("Red Magnus learned!", None, &["Giant Press".to_string()]),
        "Red Magnus learned Giant Press."
    );
    assert_eq!(
        format_skill_learn_notice("Customer Rank up!", Some(&event), &[]),
        "Customer Rank up!"
    );
}

#[test]
fn event_notice_layout_joins_unlock_banner_fragments() {
    let layout = NOTICE_STANDARD_LAYOUT;
    let mut snapshot = vec![0u8; layout.snapshot_len];
    snapshot[layout.count_offset..layout.count_offset + 2].copy_from_slice(&2i16.to_le_bytes());
    put_notice_test_row(&mut snapshot, layout, 0, "[Girl Laharl]");
    put_notice_test_row(&mut snapshot, layout, 1, "is now available!");

    assert_eq!(
        extract_notice_message_from_snapshot(&snapshot, layout),
        Some((2, "[Girl Laharl] is now available!".to_string()))
    );
}

#[test]
fn alternate_notice_layout_reads_two_rows_and_rejects_bad_counts() {
    let layout = NOTICE_ALTERNATE_LAYOUT;
    let mut snapshot = vec![0u8; layout.snapshot_len];
    snapshot[layout.count_offset..layout.count_offset + 2].copy_from_slice(&2i16.to_le_bytes());
    put_notice_test_row(&mut snapshot, layout, 0, "Received from Bonus Gauge!");
    put_notice_test_row(&mut snapshot, layout, 1, "Obtained 500 HL!");

    assert_eq!(
        extract_notice_message_from_snapshot(&snapshot, layout),
        Some((2, "Received from Bonus Gauge! Obtained 500 HL!".to_string()))
    );

    snapshot[layout.count_offset..layout.count_offset + 2].copy_from_slice(&3i16.to_le_bytes());
    assert!(extract_notice_message_from_snapshot(&snapshot, layout).is_none());
}

#[test]
fn notification_entry_joins_quest_title_and_completion_text() {
    let mut snapshot = vec![0u8; NOTIFICATION_ENTRY_SNAPSHOT_LEN];
    snapshot[NOTIFICATION_ENTRY_PRIMARY_PRESENT_OFFSET] = 1;
    snapshot[NOTIFICATION_ENTRY_SECONDARY_PRESENT_OFFSET] = 1;
    let primary = b"[Martial Training]";
    let secondary = b"has been completed!";
    snapshot[NOTIFICATION_ENTRY_PRIMARY_TEXT_OFFSET
        ..NOTIFICATION_ENTRY_PRIMARY_TEXT_OFFSET + primary.len()]
        .copy_from_slice(primary);
    snapshot[NOTIFICATION_ENTRY_SECONDARY_TEXT_OFFSET
        ..NOTIFICATION_ENTRY_SECONDARY_TEXT_OFFSET + secondary.len()]
        .copy_from_slice(secondary);

    assert_eq!(
        extract_notification_entry_message_from_snapshot(&snapshot),
        Some((2, "[Martial Training] has been completed!".to_string()))
    );

    snapshot[NOTIFICATION_ENTRY_PRIMARY_PRESENT_OFFSET] = 0;
    assert!(extract_notification_entry_message_from_snapshot(&snapshot).is_none());
}

#[test]
fn accumulates_new_rows_without_reusing_stale_rows() {
    let address = 0x10000usize;
    let mut state = ActiveDialogueState::empty();
    update_active_dialogue_state(
        &mut state,
        address,
        10,
        rows([
            "This is the Rosen Queen Co. They sell",
            "weapons, armor, and recovery items that",
            "will help you on your journey.",
        ]),
    );

    update_active_dialogue_state(
        &mut state,
        address,
        20,
        rows([
            "When you want to go outside, please ta",
            "weapons, armor, and recovery items that",
            "will help you on your journey.",
        ]),
    );
    assert_eq!(state.rows[0], "When you want to go outside, please ta");
    assert!(state.rows[1].is_empty());
    assert!(state.rows[2].is_empty());

    update_active_dialogue_state(
        &mut state,
        address,
        22,
        rows([
            "When you want to go outside, please talk",
            "to the Dimension Prinny. Of course,",
            "will help you on your journey.",
        ]),
    );
    update_active_dialogue_state(
        &mut state,
        address,
        24,
        rows([
            "",
            "to the Dimension Prinny. Of course,",
            "you can return here whenever you want.",
        ]),
    );

    assert_eq!(state.rows[0], "When you want to go outside, please talk");
    assert_eq!(state.rows[1], "to the Dimension Prinny. Of course,");
    assert_eq!(state.rows[2], "you can return here whenever you want.");

    update_active_dialogue_state(
        &mut state,
        address,
        26,
        rows(["to the Dimension Prinny. Of course,", "", ""]),
    );
    assert_eq!(state.generation, 2);
    assert_eq!(state.rows[0], "When you want to go outside, please talk");
}
#[test]
fn known_script_dialogue_confirms_for_two_frames_and_announces_once() {
    DIALOGUE_LAST_SPOKEN_HASH.store(0, Ordering::SeqCst);
    let address = 0x10000usize;
    let mut state = ActiveDialogueState::empty();
    update_active_dialogue_state(
        &mut state,
        address,
        10,
        rows([
            "This is the Netherworld Hospital.",
            "When you're injured, come here to treat",
            "your wounds.",
        ]),
    );

    assert!(take_stable_dialogue_announcement(&mut state, 10).is_none());
    assert!(take_stable_dialogue_announcement(&mut state, 11).is_none());
    assert_eq!(
        take_stable_dialogue_announcement(&mut state, 12).as_deref(),
        Some(
            "This is the Netherworld Hospital. When you're injured, come here to treat your wounds."
        )
    );
    assert!(take_stable_dialogue_announcement(&mut state, 100).is_none());
}

#[test]
fn a_closing_window_does_not_repeat_part_of_the_line() {
    let line = "Welcome to the Special Content Shop! All of the content is powerful. Use them wisely, according to the situation!";
    let mut state = ActiveDialogueState::empty();
    state.generation = 1;
    state.rows = rows(["Welcome to the Special Content Shop!", "All of", ""]);
    assert!(finish_dialogue_announcement(&mut state, line.to_string()).is_some());
    state.generation = 2;
    state.rows = rows([
        "Welcome to the Special Content Shop!",
        "wisely, according to the situation!",
        "",
    ]);
    let rest = "Welcome to the Special Content Shop! wisely, according to the situation!";
    assert!(finish_dialogue_announcement(&mut state, rest.to_string()).is_none());
    assert_eq!(state.announced_generation, 2);
    // A one-row reply and a line with anything new are always read.
    state.generation = 3;
    state.rows = rows(["Use them", "", ""]);
    assert!(finish_dialogue_announcement(&mut state, "Use them".to_string()).is_some());
    assert!(!is_dialogue_remnant(
        &rows(["Welcome to the Special Content Shop!", "Come again!", ""]),
        line
    ));
}

#[test]
fn unknown_dialogue_keeps_the_fallback_stability_window() {
    DIALOGUE_LAST_SPOKEN_HASH.store(0, Ordering::SeqCst);
    let address = 0x10000usize;
    let mut state = ActiveDialogueState::empty();
    update_active_dialogue_state(
        &mut state,
        address,
        10,
        rows([
            "Runtime-generated notice alpha.",
            "Runtime-generated notice beta.",
            "",
        ]),
    );

    assert!(script_dialogue_message_from_rows(&state.rows).is_none());
    assert!(take_stable_dialogue_announcement(&mut state, 27).is_none());
    assert_eq!(
        take_stable_dialogue_announcement(&mut state, 28).as_deref(),
        Some("Runtime-generated notice alpha. Runtime-generated notice beta.")
    );
}

#[test]
fn known_script_dialogue_does_not_wait_for_later_row_animation() {
    DIALOGUE_LAST_SPOKEN_HASH.store(0, Ordering::SeqCst);
    let address = 0x10000usize;
    let mut state = ActiveDialogueState::empty();
    update_active_dialogue_state(
        &mut state,
        address,
        10,
        rows(["want to get involved with them, dood.", "Still anim", ""]),
    );
    assert!(take_stable_dialogue_announcement(&mut state, 10).is_none());

    update_active_dialogue_state(
        &mut state,
        address,
        12,
        rows([
            "want to get involved with them, dood.",
            "Still animating onto the screen",
            "",
        ]),
    );
    assert_eq!(state.last_change_frame, 12);
    assert_eq!(
        take_stable_dialogue_announcement(&mut state, 12).as_deref(),
        Some(
            "The army under Demon Emperor Void Dark's control is called the Lost. You don't want to get involved with them, dood."
        )
    );

    update_active_dialogue_state(
        &mut state,
        address,
        14,
        rows([
            "want to get involved with them, dood.",
            "The army under Demon Emperor Void Dark's",
            "",
        ]),
    );
    assert_eq!(state.generation, 2);
    assert!(take_stable_dialogue_announcement(&mut state, 14).is_none());
    assert!(take_stable_dialogue_announcement(&mut state, 16).is_none());
    assert_eq!(state.announced_generation, state.generation);

    update_active_dialogue_state(
        &mut state,
        address + 0x1000,
        20,
        rows(["want to get involved with them, dood.", "", ""]),
    );
    assert!(take_stable_dialogue_announcement(&mut state, 20).is_none());
    assert!(take_stable_dialogue_announcement(&mut state, 22).is_some());
}

#[test]
fn exact_script_dialogue_recovers_reflowed_voiced_subtitle() {
    let subtitle = rows([
        "Of course. They need to be finished off.",
        "As a demon, it's the polite thing to do.",
        "",
    ]);
    assert_eq!(
        script_dialogue_message_from_rows(&subtitle).as_deref(),
        Some("Of course. They need to be finished off. As a demon, it's the polite thing to do.")
    );
}

#[test]
fn voiced_subtitle_prefix_recovery_accepts_consistent_two_byte_rebase() {
    let clipped = rows([
        "course. They need to be finished off.",
        "a demon, it's the polite thing to do.",
        "",
    ]);
    let complete = rows([
        "Of course. They need to be finished off.",
        "As a demon, it's the polite thing to do.",
        "",
    ]);
    assert!(dialogue_rows_may_need_prefix_recovery(&clipped));
    assert!(!dialogue_rows_may_need_prefix_recovery(&complete));
    assert!(dialogue_prefix_recovery_score(&clipped, &complete, 2).is_some());
    assert!(dialogue_prefix_recovery_score(
        &clipped,
        &rows(["Unrelated subtitle.", "Different row.", ""]),
        2,
    )
    .is_none());
}

#[test]
fn expands_unique_script_fragments_to_complete_dialogue() {
    assert_eq!(
        expand_script_dialogue_fragment("want to get involved with them, dood."),
        Some(
            "The army under Demon Emperor Void Dark's control is called the Lost. You don't want to get involved with them, dood."
        )
    );
    assert_eq!(
        expand_script_dialogue_fragment("your freedom or your life, dood."),
        Some(
            "If you encounter them, you have two choices, obey or die. You either lose your freedom or your life, dood."
        )
    );
    assert_eq!(
        expand_script_dialogue_fragment("buy, you should always consider the"),
        Some(
            "It's all up to your taste, but when you buy, you should always consider the balance between weapons and armor!"
        )
    );
    assert_eq!(
        expand_script_dialogue_fragment("for a character who is equipped with a"),
        Some(
            "The proficiency level will grow quicker for a character who is equipped with a sword that specializes in swords."
        )
    );
    assert_eq!(
        expand_script_dialogue_fragment("them faster if they specialize in swords."),
        Some(
            "As the proficiency level grows, they will learn sword skills, but they will learn them faster if they specialize in swords."
        )
    );
    assert_eq!(
        expand_script_dialogue_fragment(
            "That's a great question. Because, it takes strategy to pull off Team Attacks"
        ),
        Some(
            "That's a great question. Because, it takes strategy to pull off Team Attacks and Combos."
        )
    );
}

#[test]
fn multilingual_script_index_recovers_french_tutorial_dialogue() {
    let fragment = "Appuyez sur le touche K lorsque vous d\u{00E9}sirez";
    assert_eq!(
        expand_script_dialogue_fragment(fragment),
        Some(
            "Appuyez sur le touche K lorsque vous d\u{00E9}sirez vous adresser \u{00E0} moi ou \u{00E0} l'un des habitants du mini Sous-Monde."
        )
    );
    assert!(is_likely_active_dialogue(fragment));
}

#[test]
fn later_row_replacement_starts_a_clean_dialogue_generation() {
    DIALOGUE_LAST_SPOKEN_HASH.store(0, Ordering::SeqCst);
    let address = 0x10000usize;
    let mut state = ActiveDialogueState::empty();
    update_active_dialogue_state(
        &mut state,
        address,
        10,
        rows([
            "There are a lot of basics but I think",
            "they'll come in handy.",
            "",
        ]),
    );
    assert!(take_stable_dialogue_announcement(&mut state, 28).is_none());
    assert!(take_stable_dialogue_announcement(&mut state, 30).is_some());

    update_active_dialogue_state(
        &mut state,
        address,
        40,
        rows([
            "There are a lot of basics but I think",
            "want to get involved with them, dood.",
            "",
        ]),
    );

    assert_eq!(state.generation, 2);
    assert!(state.rows[0].is_empty());
    assert_eq!(state.rows[1], "want to get involved with them, dood.");
    assert!(take_stable_dialogue_announcement(&mut state, 40).is_none());
    assert_eq!(
        take_stable_dialogue_announcement(&mut state, 42).as_deref(),
        Some(
            "The army under Demon Emperor Void Dark's control is called the Lost. You don't want to get involved with them, dood."
        )
    );
}

#[test]
fn synthesizes_known_title_exit_item_once() {
    let mut cache = MenuCache::captured(0x10000, 0, 0, 0);
    cache.items = vec![
        MenuItem {
            index: 0,
            label: "Start".to_string(),
            flags: 0,
        },
        MenuItem {
            index: 1,
            label: "Continue".to_string(),
            flags: 0,
        },
        MenuItem {
            index: 2,
            label: "Settings".to_string(),
            flags: 0,
        },
    ];

    ensure_title_exit_item(&mut cache);
    ensure_title_exit_item(&mut cache);

    let exits: Vec<&MenuItem> = cache.items.iter().filter(|item| item.index == 3).collect();
    assert_eq!(exits.len(), 1);
    assert_eq!(exits[0].label, "Exit Game");
}

#[test]
fn anonymous_menu_rows_use_the_preinsert_count_as_their_index() {
    assert_eq!(resolve_menu_item_index(u32::MAX, 0), 0);
    assert_eq!(resolve_menu_item_index(u32::MAX, 7), 7);
    assert_eq!(resolve_menu_item_index(u32::MAX, -1), u32::MAX);
    assert_eq!(
        resolve_menu_item_index(u32::MAX, MAX_TRACKED_ITEMS_PER_MENU as i32),
        u32::MAX
    );
    assert_eq!(resolve_menu_item_index(3, 0), 3);
}

#[test]
fn embedded_menu_rows_skip_a_short_binary_prefix() {
    let mut bytes = vec![1, 2, 3];
    bytes.extend_from_slice(b"Humanoid Weapons");
    bytes.push(0);
    bytes.resize(96, 0);

    assert_eq!(
        embedded_menu_item_label(&bytes).as_deref(),
        Some("Humanoid Weapons")
    );
}

#[test]
fn embedded_menu_rows_preserve_utf8_labels_and_their_prefix() {
    let mut settings = "R\u{00E9}glages".as_bytes().to_vec();
    settings.push(0);
    settings.resize(96, 0);
    assert_eq!(
        embedded_menu_item_label(&settings).as_deref(),
        Some("R\u{00E9}glages")
    );

    let mut data = vec![1, 2, 3, 4];
    data.extend_from_slice("Donn\u{00E9}es".as_bytes());
    data.push(0);
    data.resize(96, 0);
    assert_eq!(
        embedded_menu_item_label(&data).as_deref(),
        Some("Donn\u{00E9}es")
    );
}

#[test]
fn shared_text_readers_preserve_localized_utf8() {
    let bytes = b"Donn\xC3\xA9es\0";
    let address = bytes.as_ptr() as usize;
    assert_eq!(
        unsafe { read_c_string(address, bytes.len()) }.as_deref(),
        Some("Donn\u{00E9}es")
    );
    assert_eq!(
        unsafe { read_text_assign_source(address, bytes.len()) }.as_deref(),
        Some("Donn\u{00E9}es")
    );
}

#[test]
fn weapon_tutorial_menu_fills_unreadable_middle_labels() {
    let mut cache = MenuCache::captured(0x10000, 0, 0, 0);
    cache.items = vec![
        MenuItem {
            index: 0,
            label: "Fist".to_string(),
            flags: 0,
        },
        MenuItem {
            index: 1,
            label: "Sword".to_string(),
            flags: 0,
        },
        MenuItem {
            index: 2,
            label: "Spear".to_string(),
            flags: 0,
        },
        MenuItem {
            index: 3,
            label: "r Mind".to_string(),
            flags: 0,
        },
        MenuItem {
            index: 4,
            label: "Option 5".to_string(),
            flags: 0,
        },
        MenuItem {
            index: 5,
            label: "Option 6".to_string(),
            flags: 0,
        },
        MenuItem {
            index: 6,
            label: "Staff".to_string(),
            flags: 0,
        },
        MenuItem {
            index: 7,
            label: "Back".to_string(),
            flags: 0,
        },
    ];

    ensure_known_anonymous_menu_labels(&mut cache);

    assert_eq!(label_for_index(&cache, 3), Some("Bow"));
    assert_eq!(label_for_index(&cache, 4), Some("Gun"));
    assert_eq!(label_for_index(&cache, 5), Some("Axe"));
}

#[test]
fn system_menu_poll_requires_current_input_and_live_parent_state() {
    assert!(!system_menu_input_is_current(100, 0, 0));
    assert!(!system_menu_input_is_current(100, 99, 99));
    assert!(system_menu_input_is_current(100, 100, 0));
    assert!(system_menu_input_is_current(100, 0, 100));

    assert!(system_menu_context_is_active(
        4,
        4,
        Some(SYSTEM_MENU_MAIN_MENU_ACTIVE_STATE)
    ));
    assert!(!system_menu_context_is_active(
        0,
        4,
        Some(SYSTEM_MENU_MAIN_MENU_ACTIVE_STATE)
    ));
    assert!(!system_menu_context_is_active(4, 4, Some(0)));
    assert!(!system_menu_context_is_active(4, 4, None));
}

#[test]
fn save_and_load_pointer_rows_produce_named_slot_labels() {
    assert_eq!(
        save_slot_menu_kind_from_vtable_offset(DELETE_SLOT_MENU_VTABLE_OFFSET),
        Some(SaveSlotMenuKind::Delete)
    );
    assert_eq!(
        save_slot_menu_kind_from_vtable_offset(LOAD_SLOT_MENU_VTABLE_OFFSET),
        Some(SaveSlotMenuKind::Load)
    );
    assert_eq!(
        save_slot_menu_kind_from_vtable_offset(SAVE_SLOT_MENU_VTABLE_OFFSET),
        Some(SaveSlotMenuKind::Save)
    );
    assert_eq!(
        format_save_slot_label(SaveSlotMenuKind::Load, 0, None).as_deref(),
        Some("Load autosave")
    );
    assert_eq!(
        format_save_slot_label(
            SaveSlotMenuKind::Save,
            7,
            Some("Dried Up Wasteland Cycle 2")
        )
        .as_deref(),
        Some("Save slot 7, Dried Up Wasteland Cycle 2")
    );
    assert_eq!(
        format_save_slot_label(SaveSlotMenuKind::Delete, MAX_SAVE_SLOT_ROWS, None),
        None
    );

    let base = 0x0000_0001_4000_0000usize;
    let mut outer = vec![0u8; 0x200];
    let mut record = vec![0u8; SAVE_SLOT_RECORD_MIN_SIZE];
    let outer_address = outer.as_mut_ptr() as usize;
    let control = outer_address + SAVE_SLOT_MENU_CONTROL_OFFSET;
    let record_address = record.as_mut_ptr() as usize;
    unsafe {
        ptr::write_unaligned(
            outer_address as *mut usize,
            base + LOAD_SLOT_MENU_VTABLE_OFFSET,
        );
        ptr::write_unaligned(
            (control + SAVE_SLOT_MENU_ENTRY_BASE_OFFSET + SAVE_SLOT_MENU_ENTRY_STRIDE)
                as *mut usize,
            record_address,
        );
        ptr::write_unaligned((record_address + SAVE_SLOT_RECORD_ID_OFFSET) as *mut i32, 7);
        ptr::copy_nonoverlapping(
            b"Dried Up Wasteland\0".as_ptr(),
            (record_address + SAVE_SLOT_RECORD_SUMMARY_OFFSET) as *mut u8,
            b"Dried Up Wasteland\0".len(),
        );
        assert_eq!(
            save_slot_menu_selected_label(base, control, 1, 2).as_deref(),
            Some("Load slot 7, Dried Up Wasteland")
        );
    }
}

#[test]
fn dimension_guide_controller_names_destinations_and_stages() {
    assert!(dimension_guide_session_is_new(100, 0));
    assert!(!dimension_guide_session_is_new(100, 96));
    assert!(dimension_guide_session_is_new(100, 95));
    assert_eq!(
        dimension_guide_selection_index(8, 1, 12, DIMENSION_GUIDE_MAX_DESTINATIONS),
        Some(9)
    );
    assert_eq!(
        dimension_guide_selection_index(8, 7, 10, DIMENSION_GUIDE_MAX_DESTINATIONS),
        None
    );
    assert_eq!(
        format_dimension_guide_speech("Blood Parch", 1, 5),
        "Blood Parch, 2 of 5"
    );
    assert_eq!(
        format_dimension_guide_speech("Dried Up Wasteland", 0, 4),
        "Dried Up Wasteland, 1 of 4"
    );

    let mut controller_bytes = vec![0u8; 0x2060];
    let controller = controller_bytes.as_mut_ptr() as usize;
    let destination_name = b"Blood Parch\0".to_vec();
    unsafe {
        ptr::write_unaligned(
            (controller + DIMENSION_GUIDE_DESTINATION_COUNT_OFFSET) as *mut i16,
            2,
        );
        ptr::write_unaligned(
            (controller + DIMENSION_GUIDE_DESTINATION_PAGE_OFFSET) as *mut i32,
            0,
        );
        ptr::write_unaligned(
            (controller + DIMENSION_GUIDE_DESTINATION_CURSOR_OFFSET) as *mut i32,
            1,
        );
        let destination_row = controller
            + DIMENSION_GUIDE_DESTINATION_ROWS_OFFSET
            + DIMENSION_GUIDE_DESTINATION_ROW_STRIDE;
        ptr::write_unaligned(
            (destination_row + DIMENSION_GUIDE_DESTINATION_NAME_PTR_OFFSET) as *mut usize,
            destination_name.as_ptr() as usize,
        );
        assert_eq!(
            dimension_guide_controller_selection(controller, false),
            Some((1, 2))
        );
        assert_eq!(
            dimension_guide_selected_label(0, controller, 1, false),
            Some(("Blood Parch".to_string(), 2))
        );

        ptr::write_unaligned(
            (controller + DIMENSION_GUIDE_STAGE_COUNT_OFFSET) as *mut i16,
            2,
        );
        ptr::write_unaligned(
            (controller + DIMENSION_GUIDE_STAGE_PAGE_OFFSET) as *mut i32,
            0,
        );
        ptr::write_unaligned(
            (controller + DIMENSION_GUIDE_STAGE_CURSOR_OFFSET) as *mut i32,
            1,
        );
        ptr::write_unaligned(
            (controller + DIMENSION_GUIDE_STAGE_INDEXES_OFFSET + DIMENSION_GUIDE_STAGE_INDEX_STRIDE)
                as *mut i16,
            7,
        );
        let mut catalog = vec![0u8; 8 * DIMENSION_GUIDE_DUNGEON_CATALOG_STRIDE];
        ptr::copy_nonoverlapping(
            b"Dried Up Wasteland\0".as_ptr(),
            catalog.as_mut_ptr().add(
                7 * DIMENSION_GUIDE_DUNGEON_CATALOG_STRIDE + DIMENSION_GUIDE_DUNGEON_NAME_OFFSET,
            ),
            b"Dried Up Wasteland\0".len(),
        );
        let fake_base = catalog.as_ptr() as usize - DIMENSION_GUIDE_DUNGEON_CATALOG_OFFSET;
        assert_eq!(
            dimension_guide_controller_selection(controller, true),
            Some((1, 2))
        );
        assert_eq!(
            dimension_guide_selected_label(fake_base, controller, 1, true),
            Some(("Dried Up Wasteland".to_string(), 2))
        );
    }
}
#[test]
fn structural_menu_rows_accept_a_complete_index_permutation() {
    let rows = vec![
        MenuRowSnapshot {
            stored_index: 0,
            flags: 0,
            label: Some("Fire".to_string()),
        },
        MenuRowSnapshot {
            stored_index: 1,
            flags: 0,
            label: Some("Wind".to_string()),
        },
        MenuRowSnapshot {
            stored_index: 2,
            flags: 4,
            label: Some("Ice".to_string()),
        },
    ];

    let items = standard_menu_items_from_rows(3, &rows).expect("standard rows should match");
    assert_eq!(
        items
            .iter()
            .map(|item| (item.index, item.label.as_str(), item.flags))
            .collect::<Vec<_>>(),
        vec![(0, "Fire", 0), (1, "Wind", 0), (2, "Ice", 4)]
    );
}

#[test]
fn structural_menu_rows_reject_custom_stride_false_positives() {
    let rows = vec![
        MenuRowSnapshot {
            stored_index: 0,
            flags: 0,
            label: Some("First".to_string()),
        },
        MenuRowSnapshot {
            stored_index: 0,
            flags: 0,
            label: Some("Second".to_string()),
        },
    ];

    assert_eq!(
        standard_menu_items_from_rows(2, &rows),
        Err("duplicate_stored_index")
    );
}

#[test]
fn item_master_search_requires_an_exact_sorted_id() {
    let ids = [11, 27, 105, 900, 4_001];
    assert_eq!(
        binary_search_index_by_u32(11, ids.len(), |index| Some(ids[index])),
        Some(0)
    );
    assert_eq!(
        binary_search_index_by_u32(105, ids.len(), |index| Some(ids[index])),
        Some(2)
    );
    assert_eq!(
        binary_search_index_by_u32(4_001, ids.len(), |index| Some(ids[index])),
        Some(4)
    );
    assert_eq!(
        binary_search_index_by_u32(106, ids.len(), |index| Some(ids[index])),
        None
    );
    assert_eq!(
        binary_search_index_by_u32(11, ids.len(), |index| {
            (index != 2).then_some(ids[index])
        }),
        None
    );
}

#[test]
fn shop_filtered_list_uses_visible_count_and_physical_mapping() {
    assert_eq!(
        shop_list_position(23, 1, true, 0, 2, Some(17)),
        Some((2, 17))
    );
    assert_eq!(shop_list_position(23, 1, false, 0, 0, None), Some((23, 1)));
    assert_eq!(shop_list_position(23, 1, true, 1, 2, None), Some((2, 1)));
    assert_eq!(shop_list_position(23, 2, true, 0, 2, Some(17)), None);
    assert_eq!(shop_list_position(23, 1, true, 0, 24, Some(17)), None);
    assert_eq!(shop_list_position(23, 1, true, 0, 2, Some(23)), None);
    assert_eq!(
        shop_list_position(2_017, 3, true, 0, 12, Some(2_005)),
        Some((12, 2_005))
    );
    assert_eq!(shop_list_position(3_001, 0, false, 0, 0, None), None);
}

#[test]
fn shop_item_names_reject_short_instance_codes_and_prefer_catalog_for_buy() {
    assert_eq!(
        choose_item_label(false, Some("pE"), Some("Thimble")).as_deref(),
        Some("Thimble")
    );
    assert_eq!(
        choose_item_label(false, Some("Hero's Thimble"), Some("Thimble")).as_deref(),
        Some("Hero's Thimble")
    );
    assert_eq!(
        choose_item_label(true, Some("Hero's Thimble"), Some("Thimble")).as_deref(),
        Some("Thimble")
    );
}

#[test]
fn shop_speech_uses_visible_ordinal_price_and_description_without_cell_details() {
    let mut snapshot = ShopSpeechSnapshot {
        root: 0x10000,
        mode: 0,
        category: 2,
        control: 0x10090,
        selected: 1,
        count: 3,
        physical_index: 17,
        item_record: 0x20000,
        item_master: 0x30000,
        label: "Rubber Gloves".to_string(),
        price: 100,
        description: "Wpn-Fist: I just can't get the smell of rubber off my hands!".to_string(),
    };
    assert_eq!(
        format_shop_item_speech(&snapshot),
        "Rubber Gloves, 2 of 3, 100 HL. Wpn-Fist: I just can't get the smell of rubber off my hands!"
    );

    let relocated = ShopSpeechSnapshot {
        physical_index: 18,
        item_record: 0x21000,
        item_master: 0x31000,
        ..snapshot.clone()
    };
    assert!(!shop_speech_should_announce(Some(&snapshot), &relocated));
    snapshot.category = 3;
    assert!(shop_speech_should_announce(Some(&relocated), &snapshot));
}

#[test]
fn innocent_shop_speech_tracks_items_and_exact_innocent_slots() {
    assert!(innocent_shop_committed_item_matches(0, 0x30000));
    assert!(innocent_shop_committed_item_matches(0x30000, 0x30000));
    assert!(!innocent_shop_committed_item_matches(0x31000, 0x30000));

    let snapshot = InnocentShopSpeechSnapshot {
        root: 0x10000,
        manager: 0x20000,
        control: 0x20030,
        item_selected: 1,
        item_count: 10,
        physical_index: 17,
        item_record: 0x30000,
        item_master: 0x40000,
        item_label: "Test Sword".to_string(),
        browsing: false,
        innocents: None,
        selection_stage: 0,
        slot_selected: 0,
        slot_count: 4,
        innocent_id: 7,
        innocent_name: Some("Gladiator".to_string()),
        innocent_value: Some(12),
        subdued: Some(true),
        innocent_description: Some("Add bonus points to an item's ATK.".to_string()),
    };
    assert_eq!(
        format_innocent_shop_speech(None, &snapshot),
        "Test Sword, 2 of 10. Gladiator 12, subdued, slot 1 of 4. Add bonus points to an item's ATK."
    );

    let empty_slot = InnocentShopSpeechSnapshot {
        selection_stage: 1,
        slot_selected: 1,
        innocent_id: 0,
        innocent_name: None,
        innocent_value: None,
        subdued: None,
        innocent_description: None,
        ..snapshot.clone()
    };
    assert!(innocent_shop_speech_changed(&snapshot, &empty_slot));
    assert_eq!(
        format_innocent_shop_speech(Some(&snapshot), &empty_slot),
        "Source selected: Gladiator 12, subdued, slot 1 of 4. Add bonus points to an item's ATK. Destination: Empty Innocent slot 2 of 4. Move up or down to a destination slot, then confirm to move or swap; cancel to stop."
    );

    let other_destination = InnocentShopSpeechSnapshot {
        slot_selected: 2,
        ..empty_slot.clone()
    };
    assert_eq!(
        format_innocent_shop_speech(Some(&empty_slot), &other_destination),
        "Destination: Empty Innocent slot 3 of 4. Confirm to move or swap."
    );

    let stage_only = InnocentShopSpeechSnapshot {
        selection_stage: 1,
        ..snapshot.clone()
    };
    assert!(innocent_shop_speech_changed(&snapshot, &stage_only));
    assert_eq!(
        format_innocent_shop_speech(Some(&snapshot), &stage_only),
        "Source selected: Gladiator 12, subdued, slot 1 of 4. Add bonus points to an item's ATK. Destination: Gladiator 12, subdued, slot 1 of 4. Add bonus points to an item's ATK. Move up or down to a destination slot, then confirm to move or swap; cancel to stop."
    );

    assert_eq!(
        format_innocent_shop_speech(Some(&empty_slot), &snapshot),
        "Move selection ended. Gladiator 12, subdued, slot 1 of 4. Add bonus points to an item's ATK."
    );

    let no_slots = InnocentShopSpeechSnapshot {
        slot_selected: -1,
        slot_count: 0,
        innocent_id: 0,
        innocent_name: None,
        innocent_value: None,
        subdued: None,
        innocent_description: None,
        ..snapshot
    };
    assert_eq!(
        format_innocent_shop_speech(None, &no_slots),
        "Test Sword, 2 of 10. No Innocent slots."
    );
}

#[test]
fn skill_shop_speech_is_concise_on_navigation_and_detailed_on_f12() {
    let snapshot = SkillShopSpeechSnapshot {
        root: 0x10000,
        state: SKILL_SHOP_STRENGTHEN_STATE,
        kind: SkillShopListKind::StrengthenSkill,
        character: 0x20000,
        character_name: "Killia".to_string(),
        control: 0x1BD80,
        selected: 1,
        count: 5,
        source_record: 0x30000,
        catalog_record: 0x40000,
        record_id: 27,
        label: "Macrocosm".to_string(),
        description: "Deals massive damage".to_string(),
        enhancement: Some(SkillShopEnhancementDetail {
            power_level: 0,
            area_level: 0,
            next_power_cost: Some(80),
            next_area_cost: Some(20),
            current_mana: 198,
            sp_cost: [Some(100), Some(110), None],
            shape: None,
            menu: None,
        }),
        evility: None,
    };
    assert_eq!(
        format_skill_shop_speech(None, &snapshot, false),
        "Killia. Strengthen Skill. Macrocosm, 2 of 5. Costs 100 SP. Power enhancement +0. Next Power enhancement costs 80 Mana."
    );
    assert_eq!(
        format_skill_shop_speech(None, &snapshot, true),
        "Killia. Strengthen Skill. Macrocosm, 2 of 5. Costs 100 SP. Power enhancement +0. Next Power enhancement costs 80 Mana. Deals massive damage."
    );

    let next = SkillShopSpeechSnapshot {
        selected: 2,
        source_record: 0x31000,
        catalog_record: 0x41000,
        record_id: 28,
        label: "Rising Dragon".to_string(),
        description: "A powerful follow-up.".to_string(),
        ..snapshot.clone()
    };
    assert_eq!(
        format_skill_shop_speech(Some(&snapshot), &next, false),
        "Rising Dragon, 3 of 5. Costs 100 SP. Power enhancement +0. Next Power enhancement costs 80 Mana."
    );

    let converted = SkillShopSpeechSnapshot {
        state: SKILL_SHOP_CONVERT_EVILITY_STATE,
        kind: SkillShopListKind::ConvertEvility,
        control: 0x1FE70,
        selected: 0,
        count: 7,
        source_record: 0x50000,
        catalog_record: 0x50000,
        record_id: 91,
        label: "Violence".to_string(),
        description: "Raises stats.".to_string(),
        enhancement: None,
        evility: Some(SkillShopEvilityDetail {
            mana: 250,
            current_mana: 198,
            slot_cost: Some(2),
        }),
        ..snapshot
    };
    assert_eq!(
        format_skill_shop_speech(Some(&next), &converted, false),
        "Killia, 198 Mana. Convert Evility. Violence. Gives 250 Mana. Slot cost 2. Raises stats. 1 of 7."
    );
    let learned = SkillShopSpeechSnapshot {
        kind: SkillShopListKind::LearnEvility,
        ..converted.clone()
    };
    let affordable = SkillShopSpeechSnapshot {
        selected: 1,
        evility: Some(SkillShopEvilityDetail {
            mana: 198,
            current_mana: 198,
            slot_cost: None,
        }),
        ..learned.clone()
    };
    assert_eq!(
        format_skill_shop_speech(Some(&affordable), &learned, false),
        "Violence. Costs 250 Mana, not enough Mana. Slot cost 2. Raises stats. 1 of 7."
    );
    assert_eq!(
        format_skill_shop_speech(Some(&learned), &affordable, false),
        "Violence. Costs 198 Mana. Raises stats. 2 of 7."
    );
    assert_eq!(
        context_detail_provider_name(ContextDetailProvider::InnocentShop),
        "innocent_shop"
    );
    assert_eq!(
        context_detail_provider_name(ContextDetailProvider::SkillShop),
        "skill_shop"
    );
}

#[test]
fn skill_shop_enhancement_choices_report_levels_costs_and_available_mana() {
    let snapshot_for = |selected: i32| SkillShopSpeechSnapshot {
        root: 0x10000,
        state: SKILL_SHOP_STRENGTHEN_STATE,
        kind: SkillShopListKind::StrengthenSkill,
        character: 0x20000,
        character_name: "Killia".to_string(),
        control: 0x1BD80,
        selected: 0,
        count: 1,
        source_record: 0x30000,
        catalog_record: 0x40000,
        record_id: 1001,
        label: "Fire".to_string(),
        description: "Magic: Deals fire damage.".to_string(),
        enhancement: Some(SkillShopEnhancementDetail {
            power_level: 2,
            area_level: 1,
            next_power_cost: Some(320),
            next_area_cost: Some(40),
            current_mana: 198,
            sp_cost: [Some(120), Some(130), Some(110)],
            shape: Some("Single panel".to_string()),
            menu: Some(SkillShopEnhancementMenuSnapshot {
                control: 0x23150,
                selected,
                count: 3,
                label: ["Strengthen Power", "Weaken Power", "Increase Area"][selected as usize]
                    .to_string(),
            }),
        }),
        evility: None,
    };

    let strengthen = snapshot_for(0);
    assert_eq!(
        format_skill_shop_speech(None, &strengthen, false),
        "Killia. Strengthen Skill. Fire. Strengthen Power, 1 of 3. Power enhancement +2 to +3. SP cost 120 to 130. Costs 320 Mana. 198 Mana available. Insufficient Mana."
    );
    let weaken = snapshot_for(1);
    assert_eq!(
        format_skill_shop_speech(Some(&strengthen), &weaken, false),
        "Weaken Power, 2 of 3. Power enhancement +2 to +1. SP cost 120 to 110. No Mana cost."
    );
    let area = snapshot_for(2);
    assert_eq!(
        format_skill_shop_speech(Some(&weaken), &area, false),
        "Increase Area, 3 of 3. Area enhancement +1 to +2. Costs 40 Mana. 198 Mana available."
    );
}

#[test]
fn skill_shop_area_cost_tables_match_the_game_calculator() {
    assert_eq!(skill_shop_area_enhancement_cost(3, 0, 0), Some(80));
    assert_eq!(skill_shop_area_enhancement_cost(3, 0, 7), Some(1_310_720));
    assert_eq!(skill_shop_area_enhancement_cost(4, 0, 1), Some(40));
    assert_eq!(skill_shop_area_enhancement_cost(6, 0, 6), Some(1_280));
    assert_eq!(skill_shop_area_enhancement_cost(0, 0x5DB, 7), Some(2_560));
    assert_eq!(skill_shop_area_enhancement_cost(0, 0, 7), Some(10_240));
    assert_eq!(skill_shop_area_enhancement_cost(3, 0, 8), None);
}

#[test]
fn item_description_normalization_rejects_empty_formatting() {
    assert_eq!(
        normalize_item_description("  Item:   Recovers HP.  ").as_deref(),
        Some("Item: Recovers HP.")
    );
    assert_eq!(normalize_item_description("  <c123></c>  "), None);
}

#[test]
fn item_detail_type_and_rank_follow_master_codes() {
    assert_eq!(item_type_label(0x01), Some("Fist weapon"));
    assert_eq!(item_type_label(0x08), Some("ATK Monster weapon"));
    assert_eq!(item_type_label(0x09), Some("INT Monster weapon"));
    assert_eq!(item_type_label(0x0A), Some("Armor"));
    assert_eq!(item_type_label(0x24), Some("Attack item"));
    assert_eq!(item_type_label(0x12), None);
    assert_eq!(item_rank_from_code(2), Some(2));
    assert_eq!(item_rank_from_code(138), Some(38));
    assert_eq!(item_rank_from_code(0), None);
}

#[test]
fn item_innocent_strength_matches_the_renderer() {
    assert_eq!(item_innocent_display_value(100, 30, 0), Some(30));
    assert_eq!(item_innocent_display_value(100, 80, 0), Some(50));
    assert_eq!(item_innocent_display_value(100, 30, 1), Some(60));
    assert_eq!(item_innocent_display_value(100, 80, 1), Some(100));
    assert_eq!(item_innocent_display_value(100, 0, 0), Some(1));
    assert_eq!(item_innocent_display_value(0, 10, 0), None);
    assert_eq!(item_innocent_display_value(100, 10, 3), None);
}

#[test]
fn item_detail_speaks_nonzero_stats_effects_and_innocents() {
    let detail = ItemContextDetail {
        item_id: 102,
        description: Some("Training gloves.".to_string()),
        type_code: 0x01,
        rank: Some(2),
        level: 0,
        rarity: 25,
        stats: [0, 0, 6, 0, 0, 0, -2, 6],
        move_bonus: 0,
        jump_bonus: 0,
        attack_range: 1,
        counters: 1,
        critical: 10,
        innocent_slots: 5,
        innocents: vec![ItemInnocentDetail {
            name: "Gladiator".to_string(),
            value: 12,
            subdued: true,
        }],
    };
    assert_eq!(
        item_context_detail_message("Rubber Gloves", &detail),
        "Rubber Gloves. Training gloves. Type: Fist weapon. Rank 2, Level 0, Rarity 25. Stats: ATK 6, HIT minus 2, SPD 6. Equipment effects: Range 1, Counters 1, Critical 10 percent. Innocents: 1 of 5 slots occupied: Gladiator 12, subdued."
    );

    let consumable = ItemContextDetail {
        item_id: 2_001,
        description: None,
        type_code: 0x14,
        rank: Some(1),
        level: 0,
        rarity: 0,
        stats: [0; 8],
        move_bonus: 0,
        jump_bonus: 0,
        attack_range: 0,
        counters: 0,
        critical: 0,
        innocent_slots: 0,
        innocents: Vec::new(),
    };
    assert_eq!(
        item_context_detail_message("ABC Gum", &consumable),
        "ABC Gum. Type: Recovery item. Rank 1, Level 0, Rarity 0. Stats: none."
    );
}

#[test]
fn quick_memory_check_never_accepts_unreadable_pages() {
    const PAGE: usize = 0x1000;
    const RESERVE: Dword = 0x2000;
    const READ_WRITE: Dword = 0x04;
    unsafe {
        let block =
            VirtualAlloc(ptr::null_mut(), 4 * PAGE, MEM_COMMIT | RESERVE, READ_WRITE) as usize;
        assert!(block != 0);
        ptr::write_bytes(block as *mut u8, 1, 4 * PAGE);
        assert!(is_resident_range(block, 4 * PAGE));
        assert!(is_resident_range(block + PAGE - 2, 4));
        assert!(is_readable_range(block, 4 * PAGE));

        let mut old = 0;
        for protection in [PAGE_NOACCESS, READ_WRITE | PAGE_GUARD] {
            let page = (block + 2 * PAGE) as *mut c_void;
            assert!(VirtualProtect(page, PAGE, protection, &mut old) != 0);
            assert!(!is_resident_range(block + 2 * PAGE, 4));
            assert!(!is_readable_range(block + 2 * PAGE, 4));
            assert!(!is_readable_range(block + 2 * PAGE - 2, 4));
            assert_eq!(readable_prefix_len(block, 4 * PAGE), 2 * PAGE);
            assert!(VirtualProtect(page, PAGE, READ_WRITE, &mut old) != 0);
        }

        // Not in memory yet, but fine to read.
        let fresh = VirtualAlloc(ptr::null_mut(), PAGE, MEM_COMMIT | RESERVE, READ_WRITE) as usize;
        assert!(!is_resident_range(fresh, 4));
        assert!(is_readable_range(fresh, 4));
        let reserved = VirtualAlloc(ptr::null_mut(), PAGE, RESERVE, PAGE_NOACCESS) as usize;
        assert!(!is_readable_range(reserved, 4));
        assert!(!is_readable_range(usize::MAX - 2, 8));
    }
}

#[test]
fn battle_equipment_needs_the_right_screen_and_a_running_controller() {
    assert!(battle_equipment_is_open(4, 100, 100));
    assert!(battle_equipment_is_open(4, 100, 110));
    // Closed: the kind lingers, but the controller no longer runs.
    assert!(!battle_equipment_is_open(4, 100, 111));
    assert!(!battle_equipment_is_open(4, 0, 3));
    // The skill list and the other screens of the same controller.
    for kind in [-1, 0, 1, 2, 3] {
        assert!(!battle_equipment_is_open(kind, 100, 100));
    }
}

#[test]
fn equipment_slots_match_the_five_visible_rows() {
    assert_eq!(equipment_slot_label(0), Some("Main weapon"));
    assert_eq!(equipment_slot_label(1), Some("Sub weapon"));
    assert_eq!(equipment_slot_label(2), Some("Armor 1"));
    assert_eq!(equipment_slot_label(3), Some("Armor 2"));
    assert_eq!(equipment_slot_label(4), Some("Armor 3"));
    assert_eq!(equipment_slot_label(5), None);
}

#[test]
fn character_status_detail_matches_the_shared_status_renderer_fields() {
    let detail = CharacterStatusDetail {
        name: "Killia".to_string(),
        class_name: Some("Wanderer".to_string()),
        level: 4,
        current_hp: 55,
        current_sp: 12,
        stats: [93, 29, 53, 43, 23, 35, 36, 49],
        movement: [5, 20, 1, 5, 3, 16],
        elemental_resistances: [-25, 50, 0, 0],
        weapon_resistances: [20, 20, -20, 0, 0, 0, -20, 10],
        weapon_masteries: vec![
            CharacterWeaponMasteryDetail {
                weapon_index: 0,
                grade: 20,
                level: 3,
                progress: Some((600, 2_400)),
            },
            CharacterWeaponMasteryDetail {
                weapon_index: 1,
                grade: 20,
                level: 0,
                progress: Some((0, 1_500)),
            },
            CharacterWeaponMasteryDetail {
                weapon_index: 2,
                grade: 15,
                level: 0,
                progress: Some((0, 1_500)),
            },
            CharacterWeaponMasteryDetail {
                weapon_index: 3,
                grade: 10,
                level: 0,
                progress: Some((0, 1_500)),
            },
            CharacterWeaponMasteryDetail {
                weapon_index: 4,
                grade: 10,
                level: 0,
                progress: Some((0, 1_500)),
            },
            CharacterWeaponMasteryDetail {
                weapon_index: 5,
                grade: 15,
                level: 0,
                progress: Some((0, 1_500)),
            },
            CharacterWeaponMasteryDetail {
                weapon_index: 6,
                grade: 10,
                level: 0,
                progress: Some((0, 1_500)),
            },
            CharacterWeaponMasteryDetail {
                weapon_index: 9,
                grade: 10,
                level: 2,
                progress: Some((450, 2_100)),
            },
        ],
        aptitudes: [110, 95, 125, 110, 90, 100, 90, 120],
        equipment: vec![
            Some("Thimble".to_string()),
            None,
            Some("Wrinkly Clothes".to_string()),
            None,
            None,
        ],
    };

    assert_eq!(
        character_status_detail_message(&detail),
        "Killia. Class Wanderer. Level 4. HP 55 of 93. SP 12 of 29. Stats: ATK 53, DEF 43, INT 23, RES 35, HIT 36, SPD 49. Movement: move 5, jump 20, attack range 1, throw 5, counters 3, critical 16 percent. Element resistances: fire minus 25 percent, water 50 percent, wind 0 percent, star 0 percent. Weapon resistances: fist 20 percent, sword 20 percent, spear minus 20 percent, bow 0 percent, gun 0 percent, axe 0 percent, staff minus 20 percent, monster 10 percent. Weapon mastery: fist A, level 3, progress 600 of 2400; sword A, level 0, progress 0 of 1500; spear B, level 0, progress 0 of 1500; bow C, level 0, progress 0 of 1500; gun C, level 0, progress 0 of 1500; axe B, level 0, progress 0 of 1500; staff C, level 0, progress 0 of 1500; armor C, level 2, progress 450 of 2100. Aptitudes: HP 110 percent, SP 95 percent, ATK 125 percent, DEF 110 percent, INT 90 percent, RES 100 percent, HIT 90 percent, SPD 120 percent. Equipment: main weapon Thimble, sub weapon none, armor 1 Wrinkly Clothes, armor 2 none, armor 3 none."
    );
    assert_eq!(
        status_page_detail_prompt(&detail),
        "Killia. Status. Press F1 for stats, movement, and equipment. Press F2 for resistances and aptitudes. Press F3 for weapon mastery."
    );

    let [stats, resistances, mastery] = status_page_detail_messages(&detail);
    assert!(stats.starts_with("Killia. Class Wanderer. Level 4. HP 55 of 93."));
    assert!(stats.contains("Movement: move 5, jump 20"));
    assert!(stats.contains("Equipment: main weapon Thimble"));
    assert!(!stats.contains("Element resistances"));
    assert!(!stats.contains("Weapon mastery"));
    assert!(!stats.contains("Aptitudes"));

    assert!(resistances.contains("Element resistances: fire minus 25 percent"));
    assert!(resistances.contains("Weapon resistances: fist 20 percent"));
    assert!(resistances.contains("Aptitudes: HP 110 percent"));
    assert!(!resistances.contains("Stats:"));
    assert!(!resistances.contains("Weapon mastery"));
    assert!(!resistances.contains("Equipment:"));

    assert!(mastery.starts_with("Killia. Weapon mastery: fist A, level 3"));
    assert!(!mastery.contains("Stats:"));
    assert!(!mastery.contains("Element resistances"));
    assert!(!mastery.contains("Equipment:"));

    let mut no_mastery = detail.clone();
    no_mastery.weapon_masteries.clear();
    assert_eq!(
        status_page_detail_section_message(&no_mastery, StatusPageDetailSection::Mastery),
        "Killia. No weapon mastery entries."
    );

    let mut battle = "Ally Killia, 1 of 8. Active unit. Tile 5, 1.".to_string();
    append_character_status_detail(&mut battle, &detail);
    assert!(battle.contains("Tile 5, 1. Class Wanderer. Level 4."));
    assert!(battle.ends_with("armor 3 none."));
}

#[test]
fn class_page_mastery_announces_all_six_rank_states() {
    let text = status_page_class_mastery_text;
    assert_eq!(text(-1, None), "Mastery unavailable");
    assert_eq!(text(0, None), "No mastery ranks");
    assert_eq!(text(3, None), "Mastery rank 3 of 6");
    assert_eq!(text(6, None), "Mastered, rank 6 of 6");
}

#[test]
fn class_page_reads_progress_towards_the_next_rank() {
    let text = status_page_class_mastery_text;
    assert_eq!(
        text(0, Some(40)),
        "No mastery ranks, 40 percent towards rank 1"
    );
    assert_eq!(
        text(3, Some(7)),
        "Mastery rank 3 of 6, 7 percent towards rank 4"
    );
    assert_eq!(text(6, Some(50)), "Mastered, rank 6 of 6");
    assert_eq!(class_rank_percent(26, 64), Some(40));
    assert_eq!(class_rank_percent(262_143, 262_144), Some(99));
    assert_eq!(class_rank_percent(5, 0), None);
}

#[test]
fn every_class_with_ranks_has_its_own_place_for_points() {
    let mut data = database_file("JobRank.dat");
    let records = data.split_off(4);
    let mut places = std::collections::BTreeSet::new();
    for record in records.chunks_exact(20) {
        let id = i32::from_le_bytes(record[..4].try_into().unwrap());
        let needed = u32::from_le_bytes(record[4..8].try_into().unwrap());
        if let Some(place) = class_points_place(id) {
            assert!(needed > 0 && id % 10 < 6);
            places.insert(place);
        }
    }
    assert!(places.into_iter().eq(0..47));
}

#[test]
fn unit_info_speaks_profile_title_and_complete_battle_record() {
    let detail = StatusPageUnitInfoDetail {
        profile: Some(
            "A warrior who eats a lot and promised to get revenge on Void Dark.".to_string(),
        ),
        title: Some("Surprisingly kind for a loner".to_string()),
        enemies_defeated: 42,
        allies_defeated: 1,
        defeats: 3,
        max_damage: 12_345,
        total_damage: 98_765,
    };
    assert_eq!(
        status_page_unit_info_message(
            "Killia",
            Some("Wanderer"),
            Some(4),
            &detail,
        ),
        "Killia. Unit Info. A warrior who eats a lot and promised to get revenge on Void Dark. Title Surprisingly kind for a loner. Class Wanderer. Level 4. Battle record: enemies defeated 42, allies defeated 1, times defeated 3, max damage 12345, total damage 98765."
    );
}

#[test]
fn characters_popup_and_status_headers_are_screen_driven() {
    assert_eq!(
        characters_popup_message(0, 3).as_deref(),
        Some("Equipment, 1 of 3. Change equipment.")
    );
    assert_eq!(
        characters_popup_message(1, 3).as_deref(),
        Some("Evility, 2 of 3. Change your character's Evilities.")
    );
    assert_eq!(
        characters_popup_message(2, 3).as_deref(),
        Some("Status, 3 of 3. View detailed character status.")
    );
    assert_eq!(characters_popup_message(3, 3), None);
    assert_eq!(
        status_page_sections_message(vec![
            "Killia".to_string(),
            "Status".to_string(),
            "HP 55 of 93.".to_string(),
        ]),
        "Killia. Status. HP 55 of 93."
    );
}

#[test]
fn item_command_popup_exposes_game_labels_help_and_unavailable_state() {
    assert_eq!(
        item_command_catalog_entry(0),
        Some((0x292E, 0x2931, "Use", "Item will be used."))
    );
    assert_eq!(
        item_command_catalog_entry(1),
        Some((0x292F, 0x2932, "Discard", "Item will be discarded."))
    );
    assert_eq!(
        item_command_catalog_entry(2),
        Some((0x2930, 0x2933, "Hold", "Item will be held."))
    );
    assert_eq!(
        item_command_catalog_entry(3),
        Some((
            0x2D44,
            0x2948,
            "Innocents",
            "Check the Innocents inside the item."
        ))
    );
    assert_eq!(item_command_catalog_entry(4), None);
    assert_eq!(
        format_item_command_selection(
            "Discard",
            "Item will be discarded.",
            1,
            ITEM_COMMAND_COUNT,
            false,
        )
        .as_deref(),
        Some("Discard, 2 of 4. Item will be discarded.")
    );
    assert_eq!(
        format_item_command_selection("Use", "Item will be used.", 0, ITEM_COMMAND_COUNT, true,)
            .as_deref(),
        Some("Use, 1 of 4. Unavailable. Item will be used.")
    );
}

#[test]
fn evility_management_maps_logical_rows_over_slot_widths() {
    let slot_cost = |index| match index {
        2 => Some(3),
        5 => Some(1),
        6 => Some(2),
        _ => Some(1),
    };
    assert_eq!(
        evility_management_mapped_index(0, 2, [2, 1], slot_cost),
        Some(0)
    );
    assert_eq!(
        evility_management_mapped_index(1, 2, [2, 1], slot_cost),
        Some(1)
    );
    assert_eq!(
        evility_management_mapped_index(2, 2, [2, 1], slot_cost),
        Some(2)
    );
    assert_eq!(
        evility_management_mapped_index(3, 2, [2, 1], slot_cost),
        Some(5)
    );
    assert_eq!(
        evility_management_mapped_index(4, 2, [2, 1], slot_cost),
        Some(6)
    );
}

#[test]
fn evility_management_rejects_rows_outside_the_packed_array() {
    assert_eq!(
        evility_management_mapped_index(1, 0, [2, 0], |_| Some(25)),
        None
    );
    assert_eq!(
        evility_management_mapped_index(-1, 2, [2, 1], |_| Some(1)),
        None
    );
    assert_eq!(
        evility_management_mapped_index(5, 2, [2, 1], |_| Some(1)),
        None
    );
}

#[test]
fn generic_menu_details_are_changed_and_non_redundant() {
    let previous = MenuDetailAnnouncement {
        control: 0x10000,
        detail: "First description.".to_string(),
    };
    assert!(menu_detail_is_distinct("Killia", "A wandering demon."));
    assert!(!menu_detail_is_distinct("Killia", " killia "));
    assert!(!menu_detail_should_be_appended(
        Some(&previous),
        0x10000,
        "First description."
    ));
    assert!(menu_detail_should_be_appended(
        Some(&previous),
        0x10000,
        "Second description."
    ));
    assert!(menu_detail_should_be_appended(
        Some(&previous),
        0x20000,
        "First description."
    ));
    assert_eq!(
        format_generic_menu_speech("Killia", 0, 19, Some("A wandering demon.")),
        "Killia, 1 of 19. A wandering demon."
    );
    assert_eq!(
        format_generic_menu_speech("Killia", 0, 19, None),
        "Killia, 1 of 19"
    );
}

#[test]
fn hospital_treatment_cost_matches_the_game_formula() {
    assert_eq!(
        hospital_treatment_cost_values(100, 10, 100, 10, 5, false, false),
        Some(HospitalTreatmentCost {
            total: 0,
            missing_hp: 0,
            missing_sp: 0,
        })
    );
    assert_eq!(
        hospital_treatment_cost_values(99, 10, 100, 10, 5, false, false).map(|cost| cost.total),
        Some(1)
    );
    assert_eq!(
        hospital_treatment_cost_values(98, 10, 100, 10, 5, false, false).map(|cost| cost.total),
        Some(1)
    );
    assert_eq!(
        hospital_treatment_cost_values(97, 10, 100, 10, 5, false, false).map(|cost| cost.total),
        Some(1)
    );
    assert_eq!(
        hospital_treatment_cost_values(100, 5, 100, 10, 5, false, false),
        Some(HospitalTreatmentCost {
            total: 10,
            missing_hp: 0,
            missing_sp: 5,
        })
    );
    assert_eq!(
        hospital_treatment_cost_values(0, 0, 100, 10, 5, false, false).map(|cost| cost.total),
        Some(256)
    );
    assert_eq!(
        hospital_treatment_cost_values(0, 0, 100, 10, 5, true, false).map(|cost| cost.total),
        Some(1_280)
    );
    assert_eq!(
        hospital_treatment_cost_values(0, 0, 100, 10, 5, true, true).map(|cost| cost.total),
        Some(1)
    );
}

#[test]
fn hospital_treatment_detail_reports_party_affordability() {
    assert_eq!(
        format_hospital_treatment_detail(&HospitalTreatmentQuote {
            selected_cost: 0,
            party_cost: 0,
            current_hl: 100,
            free_treatment: false,
        }),
        "No treatment needed."
    );
    assert_eq!(
        format_hospital_treatment_detail(&HospitalTreatmentQuote {
            selected_cost: 15,
            party_cost: 15,
            current_hl: 100,
            free_treatment: false,
        }),
        "Treatment costs 15 HL; 85 HL remaining."
    );
    assert_eq!(
        format_hospital_treatment_detail(&HospitalTreatmentQuote {
            selected_cost: 10,
            party_cost: 150,
            current_hl: 100,
            free_treatment: false,
        }),
        "This unit costs 10 HL. Party total 150 HL; 100 HL available, insufficient."
    );
    assert_eq!(
        format_hospital_treatment_detail(&HospitalTreatmentQuote {
            selected_cost: 0,
            party_cost: 50,
            current_hl: 100,
            free_treatment: false,
        }),
        "This unit needs no treatment. Party total 50 HL; 50 HL remaining."
    );
    assert_eq!(
        format_hospital_treatment_detail(&HospitalTreatmentQuote {
            selected_cost: 10,
            party_cost: 50,
            current_hl: 100,
            free_treatment: true,
        }),
        "This unit costs 10 HL. Party treatment normally costs 50 HL; treatment is currently free; current HL 100."
    );
}

#[test]
fn facility_panels_are_classified_from_top_level_labels() {
    assert_eq!(
        classify_facility_labels(&["Get Treated".to_string()], FACILITY_NONE),
        FACILITY_HOSPITAL
    );
    assert_eq!(
        classify_facility_labels(&["Accept Quests".to_string()], FACILITY_NONE),
        FACILITY_QUEST
    );
    assert_eq!(
        classify_facility_labels(&["Buy Item".to_string()], FACILITY_SETTINGS),
        FACILITY_SETTINGS
    );
}

#[test]
fn wide_row_character_records_require_exact_pool_alignment() {
    let pool = 0x10000;
    assert_eq!(
        strided_pool_record_index(pool, 3, CHARACTER_RECORD_STRIDE, pool),
        Some(0)
    );
    assert_eq!(
        strided_pool_record_index(
            pool,
            3,
            CHARACTER_RECORD_STRIDE,
            pool + CHARACTER_RECORD_STRIDE * 2
        ),
        Some(2)
    );
    assert_eq!(
        strided_pool_record_index(pool, 3, CHARACTER_RECORD_STRIDE, pool + 1),
        None
    );
    assert_eq!(
        strided_pool_record_index(
            pool,
            3,
            CHARACTER_RECORD_STRIDE,
            pool + CHARACTER_RECORD_STRIDE * 3
        ),
        None
    );
}

#[test]
fn wide_row_character_count_is_a_bounded_signed_word() {
    assert_eq!(bounded_character_record_count(8), Some(8));
    assert_eq!(bounded_character_record_count(1_024), Some(1_024));
    assert_eq!(bounded_character_record_count(0), None);
    assert_eq!(bounded_character_record_count(-1), None);
    assert_eq!(bounded_character_record_count(1_025), None);
}

#[test]
fn wide_row_character_labels_prefer_personal_name_then_class() {
    assert_eq!(
        choose_character_row_label(Some("Killia".to_string()), Some("Rebel".to_string()))
            .as_deref(),
        Some("Killia")
    );
    assert_eq!(
        choose_character_row_label(Some(String::new()), Some("Red Mage".to_string())).as_deref(),
        Some("Red Mage")
    );
    assert_eq!(
        choose_character_row_label(Some("Option 1".to_string()), None),
        None
    );
}

#[test]
fn settings_pages_map_selected_rows_to_config_ids() {
    assert_eq!(settings_config_id(0, 0, true), Some(0));
    assert_eq!(settings_config_id(0, 0, false), Some(1));
    assert_eq!(settings_config_id(0, 9, false), Some(10));
    assert_eq!(settings_config_id(1, 8, true), Some(0x13));
    assert_eq!(settings_config_id(2, 9, true), Some(0x1D));
    assert_eq!(settings_config_id(3, 2, true), Some(0x20));
    assert_eq!(settings_config_id(4, 1, true), Some(0x22));
    assert_eq!(settings_config_id(1, 9, true), None);
    assert_eq!(settings_config_id(4, 2, true), None);
    assert_eq!(settings_config_id(0, -1, true), None);
}

#[test]
fn settings_choices_come_from_the_marked_text() {
    for (text, choice) in [
        (
            "【Windowed】\u{3000}Full Screen\u{3000}\u{3000}Borderless\u{3000}",
            Some("Windowed"),
        ),
        (
            "\u{3000}Slowest\u{3000}\u{3000}Slow\u{3000}【Medium】\u{3000}Fast\u{3000}",
            Some("Medium"),
        ),
        ("\u{3000}日本語\u{3000}【英語】", Some("英語")),
        ("【1920x1080】", Some("1920x1080")),
        ("1280x720", Some("1280x720")),
        ("＜ 1920x1080 ＞", Some("1920x1080")),
        ("Loading...", Some("Loading")),
        ("【＊＊＊＊】", Some("unavailable")),
        ("＊＊＊＊", Some("unavailable")),
        ("【】", None),
        ("", None),
    ] {
        assert_eq!(settings_choice_text(text).as_deref(), choice, "{text}");
    }
}

#[test]
fn a_changed_setting_speaks_its_new_choice_and_never_the_old_one() {
    let on = RecordPanelSpeechSnapshot {
        kind: RecordPanelKind::Settings,
        root: 0x10000,
        context: 1,
        context_count: 4,
        control: 0x14670,
        selected: 1,
        count: 9,
        source_record: 0x20000,
        catalog_record: 0,
        record_id: 0x0C,
        label: "Ally Effects".to_string(),
        description: "Skip ally animations.".to_string(),
        setting_id: Some(0x0C),
        value: Some(0),
        value_text: Some("On".to_string()),
    };
    assert_eq!(
        format_record_panel_speech(None, &on),
        "Ally Effects, On, page 2 of 4, item 2 of 9. Skip ally animations."
    );
    let changing = RecordPanelSpeechSnapshot {
        value: Some(1),
        ..on.clone()
    };
    assert!(settings_text_is_behind(&on, &changing));
    assert_eq!(format_record_panel_speech(Some(&on), &changing), "Value 1.");
    let off = RecordPanelSpeechSnapshot {
        value_text: Some("Off".to_string()),
        ..changing
    };
    assert!(!settings_text_is_behind(&on, &off));
    assert_eq!(format_record_panel_speech(Some(&on), &off), "Off.");
    // Some choices change only on screen until they are applied.
    let shown = RecordPanelSpeechSnapshot {
        value: on.value,
        ..off
    };
    assert!(record_panel_speech_should_announce(Some(&on), &shown));
    assert_eq!(format_record_panel_speech(Some(&on), &shown), "Off.");
}

#[test]
fn settings_speech_is_full_on_row_change_and_concise_on_value_change() {
    let mut current = RecordPanelSpeechSnapshot {
        kind: RecordPanelKind::Settings,
        root: 0x10000,
        context: 2,
        context_count: 5,
        control: 0x14670,
        selected: 0,
        count: 10,
        source_record: 0x20000,
        catalog_record: 0,
        record_id: 0x14,
        label: "BGM Volume".to_string(),
        description: "Adjust the background music volume.".to_string(),
        setting_id: Some(0x14),
        value: Some(7),
        value_text: None,
    };
    assert_eq!(
        format_record_panel_speech(None, &current),
        "BGM Volume, value 7, page 3 of 5, item 1 of 10. Adjust the background music volume."
    );

    let previous = RecordPanelSpeechSnapshot {
        value: Some(6),
        ..current.clone()
    };
    assert_eq!(
        format_record_panel_speech(Some(&previous), &current),
        "Value 7."
    );
    assert!(record_panel_speech_should_announce(
        Some(&previous),
        &current
    ));

    let relocated = RecordPanelSpeechSnapshot {
        control: 0x15670,
        source_record: 0x30000,
        ..current.clone()
    };
    assert!(!record_panel_speech_should_announce(
        Some(&current),
        &relocated
    ));
    current.record_id = 0x15;
    assert!(record_panel_speech_should_announce(
        Some(&relocated),
        &current
    ));
}

#[test]
fn quest_records_use_visible_ordinals() {
    let quest = RecordPanelSpeechSnapshot {
        kind: RecordPanelKind::QuestAccept,
        root: 0x10000,
        context: 0,
        context_count: 2,
        control: 0x10098,
        selected: 1,
        count: 3,
        source_record: 0x20000,
        catalog_record: 0x30000,
        record_id: 42,
        label: "Martial Training".to_string(),
        description: "Description: A request from the Martial Artist. Completion requirements: Reach Fist mastery level 15.".to_string(),
        setting_id: None,
        value: None,
        value_text: None,
    };
    assert_eq!(
        format_record_panel_speech(None, &quest),
        "Martial Training, 2 of 3. Description: A request from the Martial Artist. Completion requirements: Reach Fist mastery level 15."
    );
}

#[test]
fn quest_master_detail_reads_all_description_lines_and_class_ranks() {
    let mut master = vec![0u8; QUEST_MASTER_RECORD_STRIDE];
    let description_lines = [
        "First description line.",
        "Second description line.",
        "Third description line.",
        "Fourth description line.",
        "Fifth description line.",
        "Quest giver",
    ];
    for (index, line) in description_lines.iter().enumerate() {
        let start = QUEST_MASTER_DESCRIPTION_BASE_OFFSET
            + index * QUEST_MASTER_DESCRIPTION_LINE_STRIDE
            + QUEST_MASTER_DESCRIPTION_LANGUAGE_STRIDE;
        master[start..start + line.len()].copy_from_slice(line.as_bytes());
    }
    master[QUEST_MASTER_CATEGORY_OFFSET] = 11;
    master[QUEST_MASTER_TARGET_BASE_OFFSET..QUEST_MASTER_TARGET_BASE_OFFSET + 4]
        .copy_from_slice(&0x4281i32.to_le_bytes());
    master[QUEST_MASTER_AMOUNT_BASE_OFFSET..QUEST_MASTER_AMOUNT_BASE_OFFSET + 4]
        .copy_from_slice(&1i32.to_le_bytes());

    let description = unsafe { quest_master_description(0, master.as_ptr() as usize) };
    let requirements = unsafe { quest_master_requirements(0, master.as_ptr() as usize) };
    assert_eq!(
        description.as_deref(),
        Some("First description line. Second description line. Third description line. Fourth description line. Fifth description line. Quest giver")
    );
    assert_eq!(
        requirements.as_deref(),
        Some("Reach Brawler class rank 2 or better")
    );
    assert_eq!(
        quest_detail_text(description, requirements),
        "Description: First description line. Second description line. Third description line. Fourth description line. Fifth description line. Quest giver. Completion requirements: Reach Brawler class rank 2 or better."
    );
}

#[test]
fn quest_requirement_labels_cover_status_record_and_chara_world_goals() {
    assert_eq!(quest_weapon_mastery_label(1), Some("Fist"));
    assert_eq!(quest_weapon_mastery_label(10), Some("Defense equipment"));
    assert_eq!(quest_status_label(2), Some("ATK"));
    assert_eq!(quest_status_label(7), Some("SPD"));
    assert_eq!(quest_record_label(6), Some("Netherworld discoveries"));
    assert_eq!(quest_class_mastery_label(0x4299), Some("Thief"));
    assert_eq!(quest_class_mastery_label(0x42E7), Some("Dark Knight"));
    assert_eq!(quest_chara_world_difficulty(3), Some("Overlord"));
    assert_eq!(quest_rarity_requirement(3), Some("epic"));
}

#[test]
fn generic_menu_speech_never_reads_numbered_placeholders() {
    assert!(is_placeholder_menu_label("Option 3"));
    assert!(!is_useful_menu_label("Option 3"));
    assert!(is_useful_menu_label("Ice"));
    assert!(is_useful_menu_label("No"));
}

#[test]
fn item_menu_detail_requires_the_exact_selected_item_label() {
    assert!(menu_item_labels_match("Wind Blessing", "Wind Blessing"));
    assert!(menu_item_labels_match(" wind blessing ", "Wind Blessing"));
    assert!(!menu_item_labels_match("Wind Blessing", "Ice Blessing"));
}

#[test]
fn focused_changed_control_beats_later_background_candidate() {
    let focused = MenuSpeechCandidate {
        control: 0x10000,
        selected: 1,
        count: 3,
        label: "Wind".to_string(),
        compact: true,
        priority: 4,
        access_call: 10,
        generation: 2,
        input_frame: 100,
    };
    let background = MenuSpeechCandidate {
        control: 0x20000,
        selected: 2,
        count: 4,
        label: "Status".to_string(),
        compact: false,
        priority: 2,
        access_call: 99,
        generation: 2,
        input_frame: 100,
    };

    assert!(menu_speech_candidate_is_preferred(
        &focused,
        Some(&background)
    ));
    assert!(!menu_speech_candidate_is_preferred(
        &background,
        Some(&focused)
    ));
}

#[test]
fn menu_object_reuse_clears_labels_and_selection_history() {
    let mut cache = MenuCache::captured(0x10000, 10, 0x20000, 1);
    cache.items.push(MenuItem {
        index: 1,
        label: "Old item".to_string(),
        flags: 0,
    });
    cache.reset_for_identity(0x30000, 20);

    assert!(cache.items.is_empty());
    assert_eq!(cache.identity, 0x30000);
    assert_eq!(cache.last_selected, i32::MIN);
    assert_eq!(cache.last_announced_selected, i32::MIN);
    assert_eq!(cache.layout, MenuControlLayout::Unknown);
    assert!(!cache.captured_by_add);
    assert!(cache.discovered_by_access_hook);
}

#[test]
fn town_destination_catalog_loads_known_rows() {
    let catalog = town_destination_catalog();
    assert!(catalog.len() >= 20);
    assert_eq!(catalog[0].name_en, "Dimension Guide");
    let hospital = catalog
        .iter()
        .find(|destination| destination.name_en == "Netherworld Hospital")
        .expect("hospital destination should exist");
    assert_eq!(hospital.x, -165);
    assert_eq!(hospital.y, 339);
    assert_eq!(
        town_destination_label(hospital),
        "Netherworld Hospital (-165, 339)"
    );
}

#[test]
fn hub_interactable_match_requires_known_event_and_character() {
    let (index, destination) = matching_town_destination(2_002_000, 3001)
        .expect("Dimension Guide actor should match the town catalog");
    assert_eq!(index, 0);
    assert_eq!(destination.name_en, "Dimension Guide");
    assert_eq!(destination.shop_type, 2_002_000);
    assert_eq!(destination.character_id, 3001);
    assert!(matching_town_destination(2_002_000, 9999)
        .is_some_and(|(_, candidate)| candidate.character_id != 9999));
}

#[test]
fn hub_interactable_preference_selects_dimension_guide() {
    let catalog = town_destination_catalog();
    let dimension_guide = catalog
        .iter()
        .position(|destination| destination.name_en == "Dimension Guide")
        .expect("Dimension Guide should exist");
    let hospital = catalog
        .iter()
        .position(|destination| destination.name_en == "Netherworld Hospital")
        .expect("Netherworld Hospital should exist");
    let candidates = vec![
        HubInteractableActor {
            slot: 9,
            address: 0x9000,
            event_id: catalog[hospital].shop_type,
            character_id: catalog[hospital].character_id,
            destination_index: hospital,
            name: None,
        },
        HubInteractableActor {
            slot: 3,
            address: 0x3000,
            event_id: catalog[dimension_guide].shop_type,
            character_id: catalog[dimension_guide].character_id,
            destination_index: dimension_guide,
            name: None,
        },
    ];

    assert_eq!(preferred_hub_interactable_index(&candidates), Some(1));
    assert_eq!(preferred_hub_interactable_index(&[]), None);
}

#[test]
fn hub_interactable_cycle_wraps_in_both_directions() {
    let catalog = town_destination_catalog();
    let dimension_guide = catalog
        .iter()
        .position(|destination| destination.name_en == "Dimension Guide")
        .expect("Dimension Guide should exist");
    let hospital = catalog
        .iter()
        .position(|destination| destination.name_en == "Netherworld Hospital")
        .expect("Netherworld Hospital should exist");
    let candidates = vec![
        HubInteractableActor {
            slot: 5,
            address: 0x5000,
            event_id: catalog[hospital].shop_type,
            character_id: catalog[hospital].character_id,
            destination_index: hospital,
            name: None,
        },
        HubInteractableActor {
            slot: 1,
            address: 0x1000,
            event_id: catalog[dimension_guide].shop_type,
            character_id: catalog[dimension_guide].character_id,
            destination_index: dimension_guide,
            name: None,
        },
    ];

    assert_eq!(cycled_hub_interactable_index(&candidates, None, 1), Some(1));
    assert_eq!(
        cycled_hub_interactable_index(&candidates, Some(&candidates[1]), 1),
        Some(0)
    );
    assert_eq!(
        cycled_hub_interactable_index(&candidates, Some(&candidates[0]), -1),
        Some(1)
    );
    assert_eq!(cycled_hub_interactable_index(&[], None, 1), None);
}

fn battle_test_unit(slot: usize, faction: u8, tile_x: i32, tile_y: i32) -> BattleUnitProbe {
    BattleUnitProbe {
        slot,
        actor: 0,
        character: 0,
        character_id: 0,
        class_id: 0,
        faction,
        level: 1,
        throw_range: 3,
        world_bits: [
            ((tile_x * 12 + 6) as f32).to_bits(),
            0,
            ((tile_y * 12 + 6) as f32).to_bits(),
        ],
        tile_x,
        tile_y,
        tile_height: i16::MIN,
        facing_angle: 0,
        geo_symbol: false,
        geo_color: None,
        geo_effect_id: i16::MIN,
        flag_block: [0; 4],
        current_hp: 10,
        max_hp: 10,
        current_sp: 5,
        max_sp: 5,
        revenge_gauge: i16::MIN,
        conditions: 0,
    }
}

fn battle_result_sample(
    slot: usize,
    name: &str,
    faction: u8,
    current_hp: i64,
    max_hp: i64,
) -> BattleResultUnitSample {
    battle_result_sample_at(slot, name, faction, current_hp, max_hp, 0, 0)
}

fn battle_result_sample_at(
    slot: usize,
    name: &str,
    faction: u8,
    current_hp: i64,
    max_hp: i64,
    tile_x: i32,
    tile_y: i32,
) -> BattleResultUnitSample {
    BattleResultUnitSample {
        slot,
        character: 0x10000 + slot * 0x100,
        character_id: slot as i32 + 100,
        faction,
        name: name.to_string(),
        current_hp,
        max_hp,
        current_sp: 5,
        max_sp: 5,
        level: 1,
        conditions: 0,
        tile_x,
        tile_y,
    }
}

#[test]
fn base_panel_is_a_tile_feature_instead_of_an_empty_unit_slot() {
    let message = unsafe {
        format_battle_cursor_announcement(
            0,
            0x20000,
            7,
            1,
            &[],
            &[],
            Some(BattlePanel::Base),
            None,
            None,
            None,
            BattleTileNarration::RegularMap,
            "",
        )
    };
    assert_eq!(message, "Tile 7, 1. Base Panel.");
}

#[test]
fn geo_panel_runtime_colors_match_the_authoritative_grid_values() {
    assert_eq!(BattleGeoColor::from_runtime(0), None);
    assert_eq!(BattleGeoColor::from_runtime(1), Some(BattleGeoColor::Red));
    assert_eq!(BattleGeoColor::from_runtime(2), Some(BattleGeoColor::Green));
    assert_eq!(BattleGeoColor::from_runtime(3), Some(BattleGeoColor::Blue));
    assert_eq!(
        BattleGeoColor::from_runtime(4),
        Some(BattleGeoColor::Yellow)
    );
    assert_eq!(
        BattleGeoColor::from_runtime(5),
        Some(BattleGeoColor::Purple)
    );
    assert_eq!(BattleGeoColor::from_runtime(6), Some(BattleGeoColor::Cyan));
    assert_eq!(BattleGeoColor::from_runtime(7), None);
    assert_eq!(BattleGeoColor::from_runtime(u8::MAX), None);
}

#[test]
fn tutorial_tile_identifies_geo_panel_and_change_symbol() {
    let mut symbol = battle_test_unit(0, 2, 6, 4);
    symbol.character_id = 4810;
    symbol.current_hp = 39;
    symbol.max_hp = 39;
    symbol.geo_symbol = true;
    symbol.geo_color = Some(BattleGeoColor::Green);
    symbol.geo_effect_id = 0;
    let units = vec![symbol];

    let message = unsafe {
        format_battle_cursor_announcement(
            0,
            0x20000,
            6,
            4,
            &[0],
            &units,
            None,
            Some(BattleGeoColor::Blue),
            None,
            None,
            BattleTileNarration::RegularTarget,
            "",
        )
    };
    assert_eq!(
        message,
        "Tile 6, 4. Map object Change Green Geo Symbol, HP 39 of 39. Blue Geo Panel."
    );
}

#[test]
fn geo_panel_effects_come_from_surviving_symbols_standing_on_that_color() {
    let mut effect_symbol = battle_test_unit(0, 2, 3, 4);
    effect_symbol.geo_symbol = true;
    effect_symbol.geo_color = Some(BattleGeoColor::Red);
    effect_symbol.geo_effect_id = 12;

    let mut duplicate = effect_symbol.clone();
    duplicate.slot = 1;
    duplicate.geo_color = Some(BattleGeoColor::Purple);
    let mut destroyed = effect_symbol.clone();
    destroyed.slot = 2;
    destroyed.current_hp = 0;
    let mut other_panel = effect_symbol.clone();
    other_panel.slot = 3;
    let mut change_symbol = effect_symbol.clone();
    change_symbol.slot = 4;
    change_symbol.geo_effect_id = 0;

    assert_eq!(
        battle_geo_panel_effect_ids(
            &[
                effect_symbol,
                duplicate,
                destroyed,
                other_panel,
                change_symbol,
            ],
            BattleGeoColor::Blue,
            &[
                (0, BattleGeoColor::Blue),
                (1, BattleGeoColor::Blue),
                (2, BattleGeoColor::Blue),
                (3, BattleGeoColor::Green),
                (4, BattleGeoColor::Blue),
            ],
        ),
        vec![12]
    );
    assert_eq!(
        format_battle_geo_panel_description(BattleGeoColor::Blue, &["Enemy Boost".to_string()],),
        "Blue Geo Panel. Effect: Enemy Boost."
    );
}

#[test]
fn exploration_modes_split_concise_and_full_tile_details() {
    let regular = unsafe {
        format_battle_cursor_announcement(
            0,
            0x20000,
            7,
            1,
            &[],
            &[],
            None,
            None,
            Some(-37),
            Some(-13),
            BattleTileNarration::RegularMap,
            "Reachable. 2 Move remaining.",
        )
    };
    assert_eq!(regular, "Tile 7, 1. Reachable. 2 Move remaining.");

    let advanced = unsafe {
        format_battle_cursor_announcement(
            0,
            0x20000,
            7,
            1,
            &[],
            &[],
            None,
            None,
            Some(-37),
            Some(-13),
            BattleTileNarration::Advanced,
            "Reachable. Cost 3 of 5.",
        )
    };
    assert_eq!(
        advanced,
        "Tile 7, 1. Reachable. Cost 3 of 5. Elevation 37, 24 above active unit. Empty."
    );
    assert_eq!(
        battle_exploration_mode_message(false),
        "Regular exploration mode. Automatic tile narration is concise."
    );
    assert_eq!(
        battle_exploration_mode_message(true),
        "Advanced exploration mode. Automatic tile narration includes elevation and full unit details."
    );
}

#[test]
fn base_panel_coordinate_is_learned_only_from_the_dispatch_roster_state() {
    let manager = 0x20000;
    let mut location = None;
    assert!(!battle_base_panel_location_matches(location, manager, 5, 4));
    assert!(!update_battle_base_panel_location(
        &mut location,
        manager,
        BATTLE_FREE_MAP_MANAGER_KIND,
        Some((5, 4)),
    ));
    assert!(update_battle_base_panel_location(
        &mut location,
        manager,
        BATTLE_DEPLOY_MANAGER_KIND,
        Some((5, 1)),
    ));
    assert!(battle_base_panel_location_matches(location, manager, 5, 1));
    assert!(!battle_base_panel_location_matches(location, manager, 5, 4));
    assert!(update_battle_base_panel_location(
        &mut location,
        0,
        BATTLE_FREE_MAP_MANAGER_KIND,
        Some((5, 1)),
    ));
    assert_eq!(location, None);
}

#[test]
fn map_direction_speech_accepts_only_an_adjacent_first_transition() {
    assert_eq!(
        classify_battle_map_direction_transition(7, 1, 7, 1),
        BattleMapDirectionTransition::Origin
    );
    assert_eq!(
        classify_battle_map_direction_transition(7, 1, 8, 2),
        BattleMapDirectionTransition::AdjacentDestination
    );
    assert_eq!(
        classify_battle_map_direction_transition(54, 25, 8, 1),
        BattleMapDirectionTransition::NonAdjacentJump
    );
    assert!(battle_map_exploration_input_window_active(
        12, 0x20000, 0x20000, 20
    ));
    assert!(!battle_map_exploration_input_window_active(
        12, 0x20000, 0x30000, 20
    ));
    assert!(!battle_map_exploration_input_window_active(
        21, 0x20000, 0x20000, 20
    ));

    let manager = 0x20000;
    if let Ok(mut pending) = BATTLE_MAP_DIRECTION_SPEECH_PENDING
        .get_or_init(|| Mutex::new(None))
        .lock()
    {
        *pending = Some(BattleMapDirectionSpeechRequest {
            manager,
            origin_x: 7,
            origin_y: 1,
            requested_frame: 10,
            expires_frame: 18,
        });
    }
    assert_eq!(
        take_battle_map_direction_transition(11, manager, 7, 1).map(|(_, transition)| transition),
        Some(BattleMapDirectionTransition::Origin)
    );
    assert_eq!(
        take_battle_map_direction_transition(12, manager, 8, 1).map(|(_, transition)| transition),
        Some(BattleMapDirectionTransition::AdjacentDestination)
    );
    assert!(take_battle_map_direction_transition(13, manager, 8, 1).is_none());
}

#[test]
fn map_direction_origin_resynchronizes_stale_captured_baselines() {
    assert_eq!(
        battle_map_direction_origin(Some((8, 1)), Some((7, 1)), (7, 1)),
        ((7, 1), "settled_current")
    );
    assert_eq!(
        battle_map_direction_origin(Some((7, 5)), Some((3, 5)), (3, 5)),
        ((3, 5), "settled_current")
    );
    assert_eq!(
        battle_map_direction_origin(Some((7, 5)), Some((3, 5)), (4, 5)),
        ((3, 5), "previous_observation")
    );
    assert_eq!(
        battle_map_direction_origin(Some((8, 1)), Some((8, 1)), (7, 1)),
        ((8, 1), "previous_observation")
    );
}

#[test]
fn free_map_cursor_baseline_survives_between_manual_input_windows() {
    let manager = 0x20000;
    let mut state = BattleCursorSpeechState::default();
    let free_map = BattleCursorSpeechSnapshot {
        manager,
        manager_kind: BATTLE_FREE_MAP_MANAGER_KIND,
        cursor_x: 7,
        cursor_y: 4,
        geo_panel: None,
        target_slot: -1,
        target_status: String::new(),
        target_context: None,
        skill_target: BattleSkillTargetSpeechSnapshot::default(),
        throw_grid_code: None,
    };
    assert!(update_battle_free_map_cursor_speech_state(
        &mut state, free_map
    ));
    assert_eq!(
        battle_free_map_cursor_speech_baseline_from_state(&state, manager),
        Some((7, 4))
    );
    assert_eq!(
        battle_free_map_cursor_speech_baseline_from_state(&state, manager + 1),
        None
    );
}

#[test]
fn free_map_cursor_baseline_survives_move_targeting_speech() {
    let manager = 0x20000;
    let mut state = BattleCursorSpeechState::default();
    assert!(update_battle_free_map_cursor_speech_state(
        &mut state,
        BattleCursorSpeechSnapshot {
            manager,
            manager_kind: BATTLE_FREE_MAP_MANAGER_KIND,
            cursor_x: 6,
            cursor_y: 1,
            geo_panel: None,
            target_slot: -1,
            target_status: String::new(),
            target_context: None,
            skill_target: BattleSkillTargetSpeechSnapshot::default(),
            throw_grid_code: None,
        }
    ));
    let move_target = BattleCursorSpeechSnapshot {
        manager,
        manager_kind: BATTLE_MOVE_TARGET_MANAGER_KIND,
        cursor_x: 8,
        cursor_y: 1,
        geo_panel: None,
        target_slot: -1,
        target_status: String::new(),
        target_context: None,
        skill_target: BattleSkillTargetSpeechSnapshot::default(),
        throw_grid_code: None,
    };
    assert!(update_battle_cursor_speech_state(&mut state, 20, &move_target).is_some());
    assert_eq!(
        battle_free_map_cursor_speech_baseline_from_state(&state, manager),
        Some((6, 1))
    );
    assert_eq!(
        state
            .spoken
            .as_ref()
            .map(|spoken| (spoken.manager_kind, spoken.cursor_x, spoken.cursor_y)),
        Some((BATTLE_MOVE_TARGET_MANAGER_KIND, 8, 1))
    );
    let free_destination = BattleCursorSpeechSnapshot {
        manager,
        manager_kind: BATTLE_FREE_MAP_MANAGER_KIND,
        cursor_x: 9,
        cursor_y: 1,
        geo_panel: None,
        target_slot: -1,
        target_status: String::new(),
        target_context: None,
        skill_target: BattleSkillTargetSpeechSnapshot::default(),
        throw_grid_code: None,
    };
    assert!(update_battle_cursor_speech_state(&mut state, 21, &free_destination).is_some());
    assert_eq!(
        battle_free_map_cursor_speech_baseline_from_state(&state, manager),
        Some((9, 1))
    );
}

#[test]
fn battle_result_speech_debounces_and_aggregates_hp_changes() {
    let mut state = BattleResultSpeechState::default();
    let manager = 0x20000;
    let baseline = battle_result_sample(1, "Haru", 1, 24, 24);
    assert!(update_battle_result_speech_state(&mut state, manager, 0, &[baseline]).is_empty());

    let first_hit = battle_result_sample(1, "Haru", 1, 20, 24);
    assert!(update_battle_result_speech_state(&mut state, manager, 12, &[first_hit]).is_empty());
    let second_hit = battle_result_sample(1, "Haru", 1, 16, 24);
    assert!(
        update_battle_result_speech_state(&mut state, manager, 18, &[second_hit.clone()])
            .is_empty()
    );
    assert!(update_battle_result_speech_state(
        &mut state,
        manager,
        18 + BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES - 1,
        &[second_hit.clone()],
    )
    .is_empty());

    let events = update_battle_result_speech_state(
        &mut state,
        manager,
        18 + BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES,
        &[second_hit],
    );
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].start_hp, 24);
    assert_eq!(events[0].current_hp, 16);
    assert_eq!(
        format_battle_result(&events[0], &BattleHitSource::default()).as_deref(),
        Some("Enemy Haru took 8 damage. HP 16 of 24.")
    );
}

#[test]
fn battle_result_speech_announces_sp_spending_after_it_settles() {
    let mut state = BattleResultSpeechState::default();
    let manager = 0x20000;
    let baseline = battle_result_sample(1, "Killia", 0, 24, 24);
    update_battle_result_speech_state(&mut state, manager, 0, &[baseline]);

    let mut spent = battle_result_sample(1, "Killia", 0, 24, 24);
    spent.current_sp = 2;
    assert!(
        update_battle_result_speech_state(&mut state, manager, 10, &[spent.clone()],).is_empty()
    );
    let events = update_battle_result_speech_state(
        &mut state,
        manager,
        10 + BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES,
        &[spent],
    );
    assert_eq!(events.len(), 1);
    assert_eq!(
        format_battle_result(&events[0], &BattleHitSource::default()).as_deref(),
        Some("Ally Killia used 3 SP. SP 2 of 5.")
    );
}

#[test]
fn battle_result_speech_reports_overload_capacity_changes_without_fake_recovery() {
    let mut state = BattleResultSpeechState::default();
    let manager = 0x20000;
    let mut baseline = battle_result_sample(1, "Red Magnus", 0, 80, 352);
    baseline.current_sp = 23;
    baseline.max_sp = 51;
    update_battle_result_speech_state(&mut state, manager, 0, &[baseline]);

    let mut transformed = battle_result_sample(1, "Red Magnus", 0, 704, 704);
    transformed.current_sp = 102;
    transformed.max_sp = 102;
    assert!(
        update_battle_result_speech_state(&mut state, manager, 10, &[transformed.clone()],)
            .is_empty()
    );
    let events = update_battle_result_speech_state(
        &mut state,
        manager,
        10 + BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES,
        &[transformed],
    );

    assert_eq!(events.len(), 1);
    assert_eq!(events[0].start_max_hp, 352);
    assert_eq!(events[0].start_max_sp, 51);
    assert_eq!(
        format_battle_result(&events[0], &BattleHitSource::default()).as_deref(),
        Some("Ally Red Magnus: HP 704 of 704, SP 102 of 102. Maximum HP was 352.")
    );
}

#[test]
fn battle_result_speech_detects_a_maximum_change_without_a_current_value_change() {
    let mut state = BattleResultSpeechState::default();
    let manager = 0x20000;
    let baseline = battle_result_sample(1, "Killia", 0, 70, 70);
    update_battle_result_speech_state(&mut state, manager, 0, &[baseline]);

    let changed_maximum = battle_result_sample(1, "Killia", 0, 70, 140);
    update_battle_result_speech_state(&mut state, manager, 10, &[changed_maximum.clone()]);
    let events = update_battle_result_speech_state(
        &mut state,
        manager,
        10 + BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES,
        &[changed_maximum],
    );

    assert_eq!(events.len(), 1);
    assert_eq!(
        format_battle_result(&events[0], &BattleHitSource::default()).as_deref(),
        Some("Ally Killia: HP 70 of 140, SP 5 of 5. Maximum HP was 70.")
    );
}

#[test]
fn battle_result_speech_keeps_zero_hp_until_its_unit_settles() {
    let mut state = BattleResultSpeechState::default();
    let manager = 0x20000;
    let baseline = battle_result_sample(1, "Haru", 1, 16, 24);
    update_battle_result_speech_state(&mut state, manager, 0, &[baseline]);

    let defeated = battle_result_sample(1, "Haru", 1, 0, 24);
    assert!(
        update_battle_result_speech_state(&mut state, manager, 1, &[defeated.clone()]).is_empty()
    );
    let events = update_battle_result_speech_state(
        &mut state,
        manager,
        1 + BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES,
        &[defeated],
    );
    assert_eq!(events.len(), 1);
    assert_eq!(
        format_battle_result(&events[0], &BattleHitSource::default()).as_deref(),
        Some("Enemy Haru defeated. 16 damage.")
    );
}

#[test]
fn battle_result_speech_settles_each_affected_unit_independently() {
    let mut state = BattleResultSpeechState::default();
    let manager = 0x20000;
    let first = battle_result_sample(1, "Haru", 1, 24, 24);
    let second = battle_result_sample(2, "Etna", 0, 30, 30);
    update_battle_result_speech_state(&mut state, manager, 0, &[first, second]);

    let first_hit = battle_result_sample(1, "Haru", 1, 20, 24);
    let second_still = battle_result_sample(2, "Etna", 0, 30, 30);
    update_battle_result_speech_state(&mut state, manager, 10, &[first_hit.clone(), second_still]);
    let first_events = update_battle_result_speech_state(
        &mut state,
        manager,
        10 + BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES,
        &[
            first_hit.clone(),
            battle_result_sample(2, "Etna", 0, 30, 30),
        ],
    );
    assert_eq!(first_events.len(), 1);
    assert_eq!(first_events[0].slot, 1);

    let second_hit = battle_result_sample(2, "Etna", 0, 25, 30);
    assert!(update_battle_result_speech_state(
        &mut state,
        manager,
        80,
        &[first_hit.clone(), second_hit.clone()],
    )
    .is_empty());
    let second_events = update_battle_result_speech_state(
        &mut state,
        manager,
        80 + BATTLE_RESULT_SPEECH_DEBOUNCE_FRAMES,
        &[first_hit, second_hit],
    );
    assert_eq!(second_events.len(), 1);
    assert_eq!(second_events[0].slot, 2);
}

#[test]
fn enemy_movement_speech_coalesces_a_route_to_its_final_tile() {
    let mut state = BattleEnemyMovementSpeechState::default();
    let manager = 0x20000;
    let baseline = battle_result_sample_at(1, "Haru", 1, 24, 24, 4, 6);
    assert!(
        update_battle_enemy_movement_speech_state(&mut state, manager, 0, &[baseline]).is_empty()
    );

    for (frame, tile_x, tile_y) in [(12, 6, 6), (24, 6, 5), (36, 6, 4)] {
        let step = battle_result_sample_at(1, "Haru", 1, 24, 24, tile_x, tile_y);
        assert!(
            update_battle_enemy_movement_speech_state(&mut state, manager, frame, &[step])
                .is_empty()
        );
    }
    let destination = battle_result_sample_at(1, "Haru", 1, 24, 24, 6, 4);
    assert!(update_battle_enemy_movement_speech_state(
        &mut state,
        manager,
        36 + BATTLE_ENEMY_MOVEMENT_SPEECH_SETTLE_FRAMES - 1,
        &[destination.clone()]
    )
    .is_empty());
    let events = update_battle_enemy_movement_speech_state(
        &mut state,
        manager,
        36 + BATTLE_ENEMY_MOVEMENT_SPEECH_SETTLE_FRAMES,
        &[destination],
    );
    assert_eq!(events.len(), 1);
    assert_eq!((events[0].origin_x, events[0].origin_y), (4, 6));
    assert_eq!((events[0].destination_x, events[0].destination_y), (6, 4));
    assert_eq!(
        format_battle_enemy_movement(&events[0]),
        "Enemy Haru moved from tile 4, 6 to tile 6, 4."
    );
}

#[test]
fn enemy_movement_speech_ignores_allies_and_identity_replacement() {
    let mut state = BattleEnemyMovementSpeechState::default();
    let manager = 0x20000;
    update_battle_enemy_movement_speech_state(
        &mut state,
        manager,
        0,
        &[
            battle_result_sample_at(1, "Etna", 0, 30, 30, 1, 1),
            battle_result_sample_at(2, "Haru", 1, 24, 24, 4, 4),
        ],
    );

    let ally_moved = battle_result_sample_at(1, "Etna", 0, 30, 30, 2, 1);
    let mut replacement = battle_result_sample_at(2, "New enemy", 1, 24, 24, 8, 8);
    replacement.character += 0x20;
    replacement.character_id += 1000;
    assert!(update_battle_enemy_movement_speech_state(
        &mut state,
        manager,
        3,
        &[ally_moved.clone(), replacement.clone()]
    )
    .is_empty());
    assert!(update_battle_enemy_movement_speech_state(
        &mut state,
        manager,
        3 + BATTLE_ENEMY_MOVEMENT_SPEECH_SETTLE_FRAMES,
        &[ally_moved, replacement]
    )
    .is_empty());
}

#[test]
fn enemy_movement_speech_sorts_simultaneous_moves_and_cancels_return() {
    let mut state = BattleEnemyMovementSpeechState::default();
    let manager = 0x20000;
    update_battle_enemy_movement_speech_state(
        &mut state,
        manager,
        0,
        &[
            battle_result_sample_at(3, "Third", 1, 10, 10, 3, 3),
            battle_result_sample_at(2, "Second", 1, 10, 10, 2, 2),
            battle_result_sample_at(1, "First", 1, 10, 10, 1, 1),
        ],
    );
    update_battle_enemy_movement_speech_state(
        &mut state,
        manager,
        3,
        &[
            battle_result_sample_at(3, "Third", 1, 10, 10, 4, 3),
            battle_result_sample_at(2, "Second", 1, 10, 10, 3, 2),
            battle_result_sample_at(1, "First", 1, 10, 10, 2, 1),
        ],
    );
    let settled = [
        battle_result_sample_at(3, "Third", 1, 10, 10, 3, 3),
        battle_result_sample_at(2, "Second", 1, 10, 10, 3, 2),
        battle_result_sample_at(1, "First", 1, 10, 10, 2, 1),
    ];
    assert!(update_battle_enemy_movement_speech_state(&mut state, manager, 6, &settled).is_empty());
    let events = update_battle_enemy_movement_speech_state(
        &mut state,
        manager,
        3 + BATTLE_ENEMY_MOVEMENT_SPEECH_SETTLE_FRAMES,
        &settled,
    );
    assert_eq!(
        events.iter().map(|event| event.slot).collect::<Vec<_>>(),
        vec![1, 2]
    );
}

#[test]
fn battle_unit_cycle_prefers_hovered_and_wraps() {
    let units = vec![
        battle_test_unit(0, 1, 7, 5),
        battle_test_unit(4, 2, 10, 1),
        battle_test_unit(7, 0, 7, 1),
    ];

    assert_eq!(cycled_battle_query_index(&units, None, Some(4), 1), Some(1));
    assert_eq!(
        cycled_battle_query_index(&units, Some(4), Some(4), 1),
        Some(2)
    );
    assert_eq!(
        cycled_battle_query_index(&units, Some(7), Some(4), 1),
        Some(0)
    );
    assert_eq!(
        cycled_battle_query_index(&units, Some(0), Some(4), -1),
        Some(2)
    );
    assert_eq!(cycled_battle_query_index(&[], None, None, 1), None);
}

#[test]
fn target_cycle_moves_the_cursor_only_where_it_is_free() {
    for kind in [
        BATTLE_MOVE_TARGET_MANAGER_KIND,
        BATTLE_LIFT_TARGET_MANAGER_KIND,
        BATTLE_THROW_TARGET_MANAGER_KIND,
    ] {
        assert_eq!(
            target_cycle_mode(kind, None),
            Some(TargetCycleMode::MoveCursor)
        );
    }
    let skill = |range| target_cycle_mode(BATTLE_SKILL_TARGET_MANAGER_KIND, range);
    assert_eq!(skill(Some(3)), Some(TargetCycleMode::MoveCursor));
    assert_eq!(skill(Some(0)), Some(TargetCycleMode::ReadOnly));
    assert_eq!(skill(None), Some(TargetCycleMode::ReadOnly));
    assert_eq!(
        target_cycle_mode(BATTLE_ACTION_TARGET_MANAGER_KIND, Some(3)),
        Some(TargetCycleMode::SelectTarget)
    );
    assert_eq!(
        target_cycle_mode(BATTLE_FREE_MAP_MANAGER_KIND, None),
        Some(TargetCycleMode::FreeMap)
    );
    for kind in [
        BATTLE_COMMAND_MANAGER_KIND,
        BATTLE_DEPLOY_MANAGER_KIND,
        BATTLE_SKILL_LIST_MANAGER_KIND,
    ] {
        assert_eq!(target_cycle_mode(kind, Some(3)), None);
    }
}

#[test]
fn attack_target_slot_resolves_the_target_actors_tile() {
    let units = vec![
        battle_test_unit(0, 1, 7, 5),
        battle_test_unit(3, 1, 9, 4),
        battle_test_unit(10, 0, 7, 4),
    ];

    assert_eq!(battle_action_target_index(&units, 0), Some(0));
    assert_eq!(battle_action_target_index(&units, 3), Some(1));
    assert_eq!(battle_action_target_index(&units, 10), Some(2));
    assert_eq!(battle_action_target_index(&units, 8), None);
    assert_eq!(battle_action_target_index(&units, -1), None);
    assert_eq!(
        battle_resolved_target_index(BATTLE_SKILL_TARGET_MANAGER_KIND, &units, 3, Some((9, 4)),),
        Some(1)
    );
    assert_eq!(
        battle_resolved_target_index(BATTLE_SKILL_TARGET_MANAGER_KIND, &units, 3, Some((7, 4)),),
        None
    );
    assert_eq!(
        battle_resolved_target_index(BATTLE_MOVE_TARGET_MANAGER_KIND, &units, 3, Some((9, 4)),),
        None
    );
    assert_eq!(battle_unit_slots_at_tile(&units, 9, 4), vec![3]);
}

#[test]
fn moving_onto_a_unit_that_can_carry_announces_a_tower() {
    let status = |cost, occupant, narration| {
        format_battle_movement_accessibility(cost, 5, 0xFD, occupant, false, narration, false)
            .unwrap()
    };
    let (tower, blocking) = (BattleMoveOccupant::Tower, BattleMoveOccupant::Blocking);
    let (regular, advanced) = (
        BattleTileNarration::RegularMap,
        BattleTileNarration::Advanced,
    );
    assert_eq!(
        status(3, tower, regular),
        "Forms a tower. 2 Move remaining."
    );
    assert_eq!(
        status(5, tower, regular),
        "Forms a tower; at movement limit."
    );
    assert_eq!(status(3, tower, advanced), "Forms a tower. Cost 3 of 5.");
    assert_eq!(
        status(7, tower, regular),
        "Occupied and out of movement range by 2."
    );
    assert_eq!(status(3, blocking, regular), "Occupied; cannot stop here.");
}

#[test]
fn only_a_unit_in_the_way_is_asked_about() {
    let occupant = |slot, surface, base_panel| unsafe {
        battle_move_occupant(0, &[], 1, slot, surface, 5, base_panel)
    };
    assert_eq!(occupant(None, 0xFD, false), BattleMoveOccupant::None);
    // Things such as a beach ball leave the tile free.
    assert_eq!(occupant(Some(2), 3, false), BattleMoveOccupant::None);
    assert_eq!(occupant(Some(2), 0xFD, true), BattleMoveOccupant::Blocking);
    // Units that cannot be read are never handed to the game.
    assert_eq!(occupant(Some(2), 0xFD, false), BattleMoveOccupant::Blocking);
}

#[test]
fn movement_accessibility_exposes_path_cost_range_and_blockers() {
    assert_eq!(
        format_battle_movement_accessibility(
            0,
            5,
            0,
            BattleMoveOccupant::None,
            true,
            BattleTileNarration::Advanced,
            true,
        )
        .as_deref(),
        Some("Current position. Move 5.")
    );
    assert_eq!(
        format_battle_movement_accessibility(
            3,
            5,
            0,
            BattleMoveOccupant::None,
            false,
            BattleTileNarration::Advanced,
            false,
        )
        .as_deref(),
        Some("Reachable. Cost 3 of 5.")
    );
    assert_eq!(
        format_battle_movement_accessibility(
            7,
            5,
            0,
            BattleMoveOccupant::None,
            false,
            BattleTileNarration::Advanced,
            false,
        )
        .as_deref(),
        Some("Out of movement range. Cost 7 of 5.")
    );
    assert_eq!(
        format_battle_movement_accessibility(
            3,
            5,
            0,
            BattleMoveOccupant::Blocking,
            false,
            BattleTileNarration::Advanced,
            false,
        )
        .as_deref(),
        Some("Occupied; cannot stop here. Cost 3 of 5.")
    );
    assert_eq!(
        format_battle_movement_accessibility(
            u8::MAX,
            5,
            0,
            BattleMoveOccupant::None,
            false,
            BattleTileNarration::Advanced,
            false,
        )
        .as_deref(),
        Some("No movement path. Move 5.")
    );
    assert_eq!(
        format_battle_movement_accessibility(
            2,
            5,
            0xFE,
            BattleMoveOccupant::None,
            false,
            BattleTileNarration::Advanced,
            false,
        )
        .as_deref(),
        Some("No movement path. Move 5.")
    );
    assert_eq!(
        format_battle_movement_accessibility(
            2,
            -1,
            0,
            BattleMoveOccupant::None,
            false,
            BattleTileNarration::Advanced,
            false,
        ),
        None
    );
    assert_eq!(
        format_battle_movement_accessibility(
            3,
            5,
            0,
            BattleMoveOccupant::None,
            false,
            BattleTileNarration::RegularMap,
            false,
        )
        .as_deref(),
        Some("Reachable. 2 Move remaining.")
    );
    assert_eq!(
        format_battle_movement_accessibility(
            7,
            5,
            0,
            BattleMoveOccupant::None,
            false,
            BattleTileNarration::RegularMap,
            false,
        )
        .as_deref(),
        Some("Out of movement range by 2.")
    );
}

#[test]
fn battle_unit_detail_contains_proven_query_fields() {
    let mut unit = battle_test_unit(7, 0, 7, 4);
    unit.level = 12;
    unit.current_hp = 25;
    unit.max_hp = 30;
    unit.current_sp = 9;
    unit.max_sp = 15;
    unit.revenge_gauge = 7_392;
    unit.facing_angle = 90;

    assert_eq!(
        format_battle_unit_description(
            &unit,
            "Seraphina",
            Some("Gorgeous Overlord"),
            None,
            true,
            true,
        ),
        "Ally Seraphina. Tile 7, 4. HP 25 of 30. Active unit. Class Gorgeous Overlord. Level 12. Facing toward increasing X. SP 9 of 15. Revenge Gauge 74 percent."
    );
}

#[test]
fn battle_facing_angles_match_the_games_four_orientation_buckets() {
    for angle in [-45, 0, 44, 360] {
        assert_eq!(battle_facing_orientation(angle), 0, "angle {angle}");
    }
    for angle in [45, 90, 134, 405] {
        assert_eq!(battle_facing_orientation(angle), 1, "angle {angle}");
    }
    for angle in [-180, -136, 135, 179, -225] {
        assert_eq!(battle_facing_orientation(angle), 2, "angle {angle}");
    }
    for angle in [-135, -90, -46, 225] {
        assert_eq!(battle_facing_orientation(angle), 3, "angle {angle}");
    }
}

#[test]
fn facing_speech_only_announces_a_turn_of_the_same_active_unit() {
    let initial = BattleFacingSpeechSnapshot {
        manager: 0x20_000,
        slot: 7,
        character: 0x30_000,
        orientation: 0,
    };
    let turned = BattleFacingSpeechSnapshot {
        orientation: 3,
        ..initial
    };
    let other_unit = BattleFacingSpeechSnapshot {
        slot: 8,
        character: 0x40_000,
        orientation: 1,
        ..initial
    };
    let other_unit_turned = BattleFacingSpeechSnapshot {
        orientation: 2,
        ..other_unit
    };
    let mut state = BattleFacingSpeechState::default();

    assert_eq!(
        update_battle_facing_speech_state(&mut state, Some(initial)),
        None
    );
    assert_eq!(
        update_battle_facing_speech_state(&mut state, Some(initial)),
        None
    );
    assert_eq!(
        update_battle_facing_speech_state(&mut state, Some(turned)),
        Some(turned)
    );
    assert_eq!(
        update_battle_facing_speech_state(&mut state, Some(other_unit)),
        None
    );
    assert_eq!(
        update_battle_facing_speech_state(&mut state, Some(other_unit_turned)),
        Some(other_unit_turned)
    );
    assert_eq!(update_battle_facing_speech_state(&mut state, None), None);
    assert_eq!(
        update_battle_facing_speech_state(&mut state, Some(other_unit_turned)),
        None
    );
}

#[test]
fn detailed_enemy_query_exposes_grid_relative_facing() {
    let mut unit = battle_test_unit(4, 1, 8, 5);
    unit.facing_angle = -90;

    assert_eq!(
        format_battle_unit_description(
            &unit,
            "Rabbit Fighter",
            Some("Fight Mistress"),
            None,
            false,
            true,
        ),
        "Enemy Rabbit Fighter. Tile 8, 5. HP 10 of 10. Class Fight Mistress. Level 1. Facing toward decreasing X. SP 5 of 5."
    );
}

#[test]
fn concise_unit_cycle_query_exposes_grid_relative_facing() {
    let mut unit = battle_test_unit(4, 1, 8, 5);
    unit.facing_angle = -90;

    assert_eq!(
        format_battle_unit_description(
            &unit,
            "Rabbit Fighter",
            Some("Fight Mistress"),
            None,
            false,
            false,
        ),
        "Enemy Rabbit Fighter. Tile 8, 5. HP 10 of 10. Facing toward decreasing X."
    );
}

#[test]
fn revenge_gauge_format_handles_bounds_and_rounding() {
    assert_eq!(
        format_battle_revenge_gauge(0).as_deref(),
        Some("Revenge Gauge empty")
    );
    assert_eq!(
        format_battle_revenge_gauge(9_935).as_deref(),
        Some("Revenge Gauge 99 percent")
    );
    assert_eq!(
        format_battle_revenge_gauge(9_999).as_deref(),
        Some("Revenge Gauge 99 percent")
    );
    assert_eq!(
        format_battle_revenge_gauge(10_000).as_deref(),
        Some("Revenge Gauge full")
    );
    assert_eq!(format_battle_revenge_gauge(-1), None);
    assert_eq!(format_battle_revenge_gauge(10_001), None);
}

#[test]
fn long_battle_text_probe_keeps_labels_and_numeric_gauges() {
    assert!(is_battle_draw_text_probe_candidate("Bonus Gauge"));
    assert!(is_battle_draw_text_probe_candidate("94%"));
    assert!(is_battle_draw_text_probe_candidate("3 / 10"));
    assert!(!is_battle_draw_text_probe_candidate("--"));
    assert!(!is_battle_draw_text_probe_candidate(
        "1234567890123456789012345"
    ));
}

#[test]
fn live_battle_identity_replaces_a_stale_cached_name() {
    let cached = Some(("Peter".to_string(), Some("Zombie".to_string())));
    let live = Some(("Johnny".to_string(), Some("Zombie".to_string())));
    assert_eq!(
        resolve_battle_unit_identity(live, cached.clone(), "Unit 3"),
        ("Johnny".to_string(), Some("Zombie".to_string()))
    );
    assert_eq!(
        resolve_battle_unit_identity(None, cached, "Unit 3"),
        ("Peter".to_string(), Some("Zombie".to_string()))
    );
}

#[test]
fn battle_unit_query_includes_geo_symbol_effect() {
    let mut unit = battle_test_unit(0, 2, 6, 4);
    unit.geo_symbol = true;
    unit.geo_color = Some(BattleGeoColor::Green);
    unit.geo_effect_id = 12;

    assert_eq!(
        format_battle_unit_description(
            &unit,
            "Green Geo Symbol",
            None,
            Some("Enemy Boost"),
            false,
            false,
        ),
        "Map object Green Geo Symbol. Tile 6, 4. Effect: Enemy Boost."
    );
}

#[test]
fn automatic_battle_cursor_speech_gates_free_map_on_manual_input() {
    let manager = 0x20000;
    let mut context_state = BattleCursorSpeechState::default();
    assert_eq!(
        update_battle_target_context(
            &mut context_state,
            manager,
            BATTLE_ITEM_LIST_MANAGER_KIND,
            None,
        ),
        Some(BattleTargetContext::Item)
    );
    assert_eq!(
        update_battle_target_context(
            &mut context_state,
            manager,
            BATTLE_SKILL_TARGET_MANAGER_KIND,
            None,
        ),
        Some(BattleTargetContext::Item)
    );
    assert!(is_battle_targeting_manager_kind(
        BATTLE_MOVE_TARGET_MANAGER_KIND
    ));
    assert!(is_battle_targeting_manager_kind(
        BATTLE_ACTION_TARGET_MANAGER_KIND
    ));
    assert!(is_battle_targeting_manager_kind(
        BATTLE_SKILL_TARGET_MANAGER_KIND
    ));
    assert!(is_battle_targeting_manager_kind(
        BATTLE_LIFT_TARGET_MANAGER_KIND
    ));
    assert!(is_battle_targeting_manager_kind(
        BATTLE_THROW_TARGET_MANAGER_KIND
    ));
    for manager_kind in [0, 10, 21, 22, 40, 50, 100] {
        assert!(!is_battle_targeting_manager_kind(manager_kind));
    }
    assert!(is_battle_cursor_speech_manager_kind(
        BATTLE_FREE_MAP_MANAGER_KIND,
        true
    ));
    assert!(!is_battle_cursor_speech_manager_kind(
        BATTLE_FREE_MAP_MANAGER_KIND,
        false
    ));
    assert!(is_battle_cursor_speech_manager_kind(
        BATTLE_ACTION_TARGET_MANAGER_KIND,
        false
    ));
    assert_eq!(
        format_battle_targeting_announcement(
            BATTLE_SKILL_TARGET_MANAGER_KIND,
            Some(BattleTargetContext::SpecialSkill),
            "",
            "Tile 7, 1. Empty.",
            "Out of range.",
            0,
            None,
            true,
            true,
        ),
        "Special Skill range. Tile 7, 1. Empty. Out of range."
    );
    assert_eq!(
        format_battle_targeting_announcement(
            BATTLE_SKILL_TARGET_MANAGER_KIND,
            Some(BattleTargetContext::Item),
            "",
            "Tile 7, 1. Ally Killia, HP 24 of 24.",
            "In range.",
            0,
            None,
            true,
            true,
        ),
        "Item target. Tile 7, 1. Ally Killia, HP 24 of 24. In range."
    );
    let mut overload_context_state = BattleCursorSpeechState::default();
    assert_eq!(
        update_battle_target_context(
            &mut overload_context_state,
            manager,
            BATTLE_COMMAND_MANAGER_KIND,
            Some(BattleTargetContext::Overload),
        ),
        Some(BattleTargetContext::Overload)
    );
    assert_eq!(
        update_battle_target_context(
            &mut overload_context_state,
            manager,
            BATTLE_SKILL_TARGET_MANAGER_KIND,
            None,
        ),
        Some(BattleTargetContext::Overload)
    );
    assert_eq!(
        format_battle_targeting_announcement(
            BATTLE_SKILL_TARGET_MANAGER_KIND,
            Some(BattleTargetContext::Overload),
            "",
            "Tile 8, 10. Ally Red Magnus, HP 80 of 352.",
            "In range.",
            0,
            None,
            true,
            true,
        ),
        "Overload target. Tile 8, 10. Ally Red Magnus, HP 80 of 352. In range."
    );
    assert_eq!(
        format_battle_targeting_announcement(
            BATTLE_THROW_TARGET_MANAGER_KIND,
            None,
            "",
            "Tile 11, 5. Empty.",
            "",
            3,
            Some(5),
            true,
            true,
        ),
        "Throw destination. Tower of 3. Maximum range 5 panels. Tile 11, 5. Empty."
    );
    assert_eq!(
        format_battle_targeting_announcement(
            BATTLE_SKILL_TARGET_MANAGER_KIND,
            Some(BattleTargetContext::SpecialSkill),
            "",
            "Tile 8, 1. Empty.",
            "Out of range.",
            0,
            None,
            false,
            true,
        ),
        "Tile 8, 1. Empty. Out of range."
    );
    assert_eq!(
        format_battle_targeting_announcement(
            BATTLE_SKILL_TARGET_MANAGER_KIND,
            Some(BattleTargetContext::SpecialSkill),
            "",
            "Tile 8, 1. Empty.",
            "Attack zone height problem.",
            0,
            None,
            false,
            false,
        ),
        "Attack zone height problem."
    );
    assert_eq!(
        format_battle_coordinate_followup(8, 1, "Attack zone height problem."),
        "Tile 8, 1. Attack zone height problem."
    );
    assert_eq!(
        format_battle_target_status_for_narration(
            "Ally unit in range.",
            BattleTileNarration::RegularTarget,
        ),
        "In range."
    );
    assert_eq!(
        format_battle_target_status_for_narration(
            "Ally unit in range.",
            BattleTileNarration::Advanced,
        ),
        "Ally unit in range."
    );
    assert!(!is_battle_cursor_speech_manager_kind(21, true));
    assert!(is_battle_direction_key("W"));
    assert!(is_battle_direction_key("GamepadDpadLeft"));
    assert!(!is_battle_direction_key("Z"));
}

#[test]
fn command_return_and_idle_entry_restore_free_map_cursor_origins() {
    assert_eq!(
        battle_free_map_cursor_baseline_source(BATTLE_COMMAND_MANAGER_KIND, false, false),
        Some("command")
    );
    assert_eq!(
        battle_free_map_cursor_baseline_source(BATTLE_COMMAND_MANAGER_KIND, true, true),
        Some("command")
    );
    assert_eq!(
        battle_free_map_cursor_baseline_source(BATTLE_FREE_MAP_MANAGER_KIND, false, false),
        Some("idle_entry")
    );
    assert_eq!(
        battle_free_map_cursor_baseline_source(BATTLE_FREE_MAP_MANAGER_KIND, false, true),
        None
    );
    assert_eq!(
        battle_free_map_cursor_baseline_source(BATTLE_FREE_MAP_MANAGER_KIND, true, false),
        None
    );
    assert_eq!(
        battle_free_map_cursor_baseline_source(BATTLE_MOVE_TARGET_MANAGER_KIND, false, false),
        None
    );
}

#[test]
fn battle_cursor_change_separates_mode_tile_and_late_status_speech() {
    let initial = BattleCursorSpeechSnapshot {
        manager: 0x20000,
        manager_kind: BATTLE_SKILL_TARGET_MANAGER_KIND,
        cursor_x: 6,
        cursor_y: 9,
        geo_panel: None,
        target_slot: -1,
        target_status: String::new(),
        target_context: Some(BattleTargetContext::SpecialSkill),
        skill_target: BattleSkillTargetSpeechSnapshot::default(),
        throw_grid_code: None,
    };
    assert_eq!(
        battle_cursor_speech_change(None, &initial),
        Some((true, true, false, true))
    );
    assert_eq!(battle_cursor_speech_change(Some(&initial), &initial), None);
    let recolored = BattleCursorSpeechSnapshot {
        geo_panel: Some(BattleGeoColor::Blue),
        ..initial.clone()
    };
    assert_eq!(
        battle_cursor_speech_change(Some(&initial), &recolored),
        Some((false, true, false, true))
    );

    let moved = BattleCursorSpeechSnapshot {
        cursor_x: 7,
        ..initial.clone()
    };
    assert_eq!(
        battle_cursor_speech_change(Some(&initial), &moved),
        Some((false, true, false, true))
    );
    let settled = BattleCursorSpeechSnapshot {
        target_status: "Out of range.".to_string(),
        ..moved.clone()
    };
    assert_eq!(
        battle_cursor_speech_change(Some(&moved), &settled),
        Some((false, false, false, true))
    );
    let targeted = BattleCursorSpeechSnapshot {
        target_slot: 3,
        ..settled.clone()
    };
    assert_eq!(
        battle_cursor_speech_change(Some(&settled), &targeted),
        Some((false, false, true, false))
    );
    let area_targeted = BattleCursorSpeechSnapshot {
        skill_target: BattleSkillTargetSpeechSnapshot {
            attack_map_id: Some(3000),
            orientation: Some(0),
            resolved_target_slots: Some(vec![3, 7]),
        },
        ..targeted.clone()
    };
    assert_eq!(
        battle_cursor_speech_change(Some(&targeted), &area_targeted),
        Some((false, true, false, true))
    );
    let rotated_area = BattleCursorSpeechSnapshot {
        skill_target: BattleSkillTargetSpeechSnapshot {
            orientation: Some(1),
            ..area_targeted.skill_target.clone()
        },
        ..area_targeted.clone()
    };
    assert_eq!(
        battle_cursor_speech_change(Some(&area_targeted), &rotated_area),
        Some((false, true, false, true))
    );
    let changed_area_targets = BattleCursorSpeechSnapshot {
        skill_target: BattleSkillTargetSpeechSnapshot {
            resolved_target_slots: Some(vec![7]),
            ..rotated_area.skill_target.clone()
        },
        ..rotated_area.clone()
    };
    assert_eq!(
        battle_cursor_speech_change(Some(&rotated_area), &changed_area_targets),
        Some((false, false, true, false))
    );

    let throw_blocked = BattleCursorSpeechSnapshot {
        manager_kind: BATTLE_THROW_TARGET_MANAGER_KIND,
        throw_grid_code: Some(2),
        ..initial.clone()
    };
    let throw_valid = BattleCursorSpeechSnapshot {
        throw_grid_code: Some(0),
        ..throw_blocked.clone()
    };
    assert_eq!(
        battle_cursor_speech_change(Some(&throw_blocked), &throw_valid),
        Some((false, true, false, true))
    );

    let attack = BattleCursorSpeechSnapshot {
        manager_kind: BATTLE_ACTION_TARGET_MANAGER_KIND,
        target_slot: 3,
        target_status: String::new(),
        ..initial.clone()
    };
    let next_attack = BattleCursorSpeechSnapshot {
        target_slot: 4,
        ..attack.clone()
    };
    assert_eq!(
        battle_cursor_speech_change(Some(&attack), &next_attack),
        Some((false, true, false, true))
    );

    let mut state = BattleCursorSpeechState::default();
    let spoken = (100..120)
        .filter_map(|frame| {
            let current = match frame {
                100..=106 => &initial,
                107..=108 => &moved,
                _ => &settled,
            };
            update_battle_cursor_speech_state(&mut state, frame, current)
                .map(|change| (frame, change))
        })
        .collect::<Vec<_>>();
    // The tile and its late status are read once, together.
    assert_eq!(
        spoken,
        [
            (103, (true, true, false, true)),
            (112, (false, true, false, true))
        ]
    );
}

#[test]
fn battle_elevation_is_normalized_and_relative_to_the_active_unit() {
    assert_eq!(
        format_battle_elevation(Some(-37), Some(-13)).as_deref(),
        Some("Elevation 37, 24 above active unit.")
    );
    assert_eq!(
        format_battle_elevation(Some(-13), Some(-37)).as_deref(),
        Some("Elevation 13, 24 below active unit.")
    );
    assert_eq!(
        format_battle_elevation(Some(-13), Some(-13)).as_deref(),
        Some("Elevation 13.")
    );
    assert_eq!(format_battle_elevation(Some(i16::MIN), Some(-13)), None);
}

#[test]
fn tile_unit_detail_tracks_the_selected_exploration_mode() {
    let mut unit = battle_test_unit(0, 1, 7, 5);
    unit.level = 12;
    unit.current_hp = 25;
    unit.max_hp = 30;
    unit.current_sp = 9;
    unit.max_sp = 15;
    unit.revenge_gauge = 7_392;

    assert_eq!(
        format_battle_cursor_unit_description(
            &unit,
            "Patrick",
            Some("Fighter"),
            None,
            BattleUnitNarrationDetail::Concise,
        ),
        "Enemy Patrick, HP 25 of 30, facing toward increasing Y."
    );
    assert_eq!(
        format_battle_cursor_unit_description(
            &unit,
            "Patrick",
            Some("Fighter"),
            None,
            BattleUnitNarrationDetail::Target,
        ),
        "Enemy Patrick, HP 25 of 30."
    );
    assert_eq!(
        format_battle_cursor_unit_description(
            &unit,
            "Patrick",
            Some("Fighter"),
            None,
            BattleUnitNarrationDetail::Full,
        ),
        "Enemy Patrick, HP 25 of 30, Fighter, level 12, facing toward increasing Y, SP 9 of 15, Revenge Gauge 74 percent."
    );
}

fn stack_battle_tower(units: &mut [BattleUnitProbe]) {
    let slots = units.iter().map(|unit| unit.slot).collect::<Vec<_>>();
    for (index, unit) in units.iter_mut().enumerate() {
        let below = if index == 0 { 0xFFFF } else { slots[index - 1] };
        let above = slots.get(index + 1).copied().unwrap_or(0xFFFF);
        unit.flag_block[1] = (below as u64) << 48;
        unit.flag_block[2] = ((unit.slot as u64) << 32) | above as u64;
    }
}

#[test]
fn target_cycle_goes_nearest_first_from_where_the_round_started() {
    let mut defeated = battle_test_unit(5, 1, 5, 5);
    defeated.current_hp = 0;
    let units = vec![
        battle_test_unit(1, 1, 9, 9),
        battle_test_unit(2, 1, 6, 5),
        battle_test_unit(3, 1, 2, 5),
        battle_test_unit(4, 0, 5, 6),
        defeated,
    ];
    let ids = |mode, attackable: &[i32]| {
        target_cycle_stops(
            &units,
            &[(30.0, 30.0)],
            BattleUnitCycleKind::Enemy,
            mode,
            (5, 5),
            attackable,
        )
        .iter()
        .map(|stop| stop.id)
        .collect::<Vec<_>>()
    };
    use CycleStopId::{Panel, Unit};
    assert_eq!(
        ids(TargetCycleMode::FreeMap, &[]),
        vec![Unit(2), Unit(3), Panel(2, 2), Unit(1)]
    );
    // Whoever can be attacked comes before the rest, however far away.
    assert_eq!(
        ids(TargetCycleMode::SelectTarget, &[1, 3]),
        vec![Unit(3), Unit(1), Unit(2)]
    );
}

#[test]
fn target_cycle_counts_a_tile_once_where_the_cursor_jumps() {
    let units = vec![battle_test_unit(1, 0, 7, 1), battle_test_unit(2, 0, 7, 1)];
    let count = |mode| {
        target_cycle_stops(
            &units,
            &[(90.0, 18.0)],
            BattleUnitCycleKind::Ally,
            mode,
            (0, 0),
            &[],
        )
        .len()
    };
    assert_eq!(count(TargetCycleMode::MoveCursor), 1);
    assert_eq!(count(TargetCycleMode::ReadOnly), 2);
}

#[test]
fn target_cycle_continues_after_the_current_stop_and_wraps() {
    let stops = [1, 3, 9].map(|slot| CycleStop {
        id: CycleStopId::Unit(slot),
        tile: (slot as i32, 1),
        world: (6.0, 6.0),
    });
    let next = |slot: Option<usize>| next_target_cycle_index(&stops, slot.map(CycleStopId::Unit));
    assert_eq!(next(None), Some(0));
    assert_eq!(next(Some(1)), Some(1));
    assert_eq!(next(Some(9)), Some(0));
    // The last unit is gone.
    assert_eq!(next(Some(4)), Some(0));
    assert_eq!(next_target_cycle_index(&[], None), None);
}

#[test]
fn attack_target_follows_the_games_selection() {
    let targets = [0, 9];
    assert_eq!(attack_target_choice(&targets, Some(0)), Some((0, 0)));
    assert_eq!(attack_target_choice(&targets, Some(1)), Some((1, 9)));
    assert_eq!(attack_target_choice(&targets, Some(2)), None);
    assert_eq!(attack_target_choice(&targets, Some(-1)), None);
    assert_eq!(attack_target_choice(&targets, None), None);
}

#[test]
fn attack_target_rows_scroll_only_as_far_as_needed() {
    assert_eq!(attack_target_row(2, 4, 0), (2, 0));
    assert_eq!(attack_target_row(6, 10, 0), (6, 0));
    assert_eq!(attack_target_row(8, 10, 0), (6, 2));
    assert_eq!(attack_target_row(1, 10, 3), (0, 1));
    assert_eq!(attack_target_row(9, 10, 3), (6, 3));
    assert_eq!(attack_target_row(0, 1, 5), (0, 0));
}

#[test]
fn towers_are_found_from_any_member_and_read_bottom_to_top() {
    let mut units = vec![
        battle_test_unit(20, 0, 2, 9),
        battle_test_unit(17, 0, 2, 9),
        battle_test_unit(18, 0, 2, 9),
    ];
    stack_battle_tower(&mut units);
    units.push(battle_test_unit(0, 0, 4, 8));
    for slot in [17, 18, 20] {
        assert_eq!(battle_tower_with(&units, slot), vec![20, 17, 18]);
    }
    assert!(battle_tower_with(&units, 0).is_empty());
    assert_eq!(battle_unit_slots_at_tile(&units, 2, 9), vec![20, 17, 18]);
    let position = |slot| format_battle_tower_position(&units, slot);
    assert_eq!(position(20).as_deref(), Some("Bottom of a tower of 3."));
    assert_eq!(
        position(17).as_deref(),
        Some("Number 2 from the bottom in a tower of 3.")
    );
    assert_eq!(position(18).as_deref(), Some("Top of a tower of 3."));
    assert_eq!(position(0), None);
    let stops = target_cycle_stops(
        &units,
        &[],
        BattleUnitCycleKind::Ally,
        TargetCycleMode::MoveCursor,
        (2, 9),
        &[],
    );
    assert_eq!(
        stops.iter().map(|stop| stop.id).collect::<Vec<_>>(),
        vec![CycleStopId::Unit(20), CycleStopId::Unit(0)]
    );
}

#[test]
fn tower_links_that_form_a_loop_end() {
    let mut units = vec![battle_test_unit(1, 0, 2, 9), battle_test_unit(2, 0, 2, 9)];
    stack_battle_tower(&mut units);
    units[0].flag_block[1] = 2u64 << 48;
    units[1].flag_block[2] = (2u64 << 32) | 1;
    assert_eq!(battle_tower_with(&units, 1).len(), 2);
}

#[test]
fn tower_skills_say_how_tall_the_tower_is_and_what_blocks_them() {
    let note = |skill, unavailable, size, monster| {
        format_battle_tower_skill_note(skill, unavailable, size, "Geese", monster)
    };
    assert_eq!(
        note(955, true, 8, true).as_deref(),
        Some(
            "This tower has 8 units. Geese, at the top, is a monster. This skill needs a humanoid there."
        )
    );
    assert_eq!(
        note(957, false, 8, true).as_deref(),
        Some("This tower has 8 units.")
    );
    assert_eq!(
        note(956, true, 2, true).as_deref(),
        Some("This tower has 2 units.")
    );
    assert_eq!(note(201, true, 8, true), None);
    assert_eq!(note(955, true, 1, true), None);
    let mut unit = battle_test_unit(24, 0, 4, 8);
    unit.flag_block[0] = 0x0101_0000_0001_0000;
    assert!(battle_unit_is_monster(&unit));
    unit.flag_block[0] = 0x0101_0000_0000_005A;
    assert!(!battle_unit_is_monster(&unit));
}

#[test]
fn battle_tower_follows_the_actor_link_chain() {
    let mut carrier = battle_test_unit(16, 0, 10, 1);
    let mut middle = battle_test_unit(17, 0, 10, 1);
    let mut top = battle_test_unit(18, 0, 10, 1);
    carrier.flag_block[2] = (16u64 << 32) | 17;
    middle.flag_block[2] = (17u64 << 32) | 18;
    top.flag_block[2] = (18u64 << 32) | 0xFFFF;
    assert_eq!(
        battle_tower_slots(&[carrier, middle, top], 16),
        vec![16, 17, 18]
    );
}

#[test]
fn battle_throw_grid_radius_is_only_a_diagnostic_cross_check() {
    fn throw_mask(side: usize, origin_x: i32, origin_y: i32, radius: usize) -> Vec<i16> {
        let mut cells = vec![2; side * side];
        for x in 0..side {
            for y in 0..side {
                if origin_x.abs_diff(x as i32) as usize + origin_y.abs_diff(y as i32) as usize
                    <= radius
                {
                    cells[x * side + y] = 0;
                }
            }
        }
        cells[origin_x as usize * side + origin_y as usize] = 1;
        cells
    }

    let two_character_tower = throw_mask(32, 12, 12, 4);
    let three_character_tower = throw_mask(32, 12, 12, 5);
    assert_eq!(
        battle_throw_grid_radius_from_cells(&two_character_tower, 32, 12, 12),
        Some(4)
    );
    assert_eq!(
        battle_throw_grid_radius_from_cells(&three_character_tower, 32, 12, 12),
        Some(5)
    );

    let stale_grid = vec![0; 32 * 32];
    assert_eq!(
        battle_throw_grid_radius_from_cells(&stale_grid, 32, 12, 12),
        None
    );
}

#[test]
fn battle_throw_grid_codes_expose_actual_cursor_validity() {
    assert_eq!(
        battle_throw_tile_status(0),
        BattleThrowTileStatus::ValidLanding
    );
    assert_eq!(
        battle_throw_tile_status(2),
        BattleThrowTileStatus::OutOfRange
    );
    assert_eq!(battle_throw_tile_status(3), BattleThrowTileStatus::NoPanel);
    assert_eq!(
        battle_throw_tile_status(4),
        BattleThrowTileStatus::LandingBlocked
    );
    assert_eq!(
        battle_throw_tile_status(5),
        BattleThrowTileStatus::LandingTooHigh
    );
    assert_eq!(
        battle_throw_tile_status(10),
        BattleThrowTileStatus::PathBlocked
    );
    assert_eq!(
        battle_throw_tile_status(11),
        BattleThrowTileStatus::PathTooHigh
    );
    assert_eq!(
        battle_throw_tile_status(1019),
        BattleThrowTileStatus::Occupied(19)
    );
    assert_eq!(
        format_battle_throw_tile_status(Some(0), Some(3), Some(5)),
        "Valid landing, 3 panels from carrier."
    );
    assert_eq!(
        format_battle_throw_tile_status(Some(2), Some(6), Some(3)),
        "Out of Throw range by 3 panels."
    );
    assert_eq!(
        format_battle_throw_tile_status(Some(1019), Some(2), Some(5)),
        "Valid occupied throw target, 2 panels from carrier."
    );
}

#[test]
fn battle_throw_range_and_facing_preview_use_character_fields() {
    let mut relay = battle_test_unit(19, 0, 13, 7);
    relay.throw_range = 5;
    relay.facing_angle = 0;
    assert_eq!(battle_unit_throw_range(&relay), Some(5));
    assert_eq!(battle_throw_unchecked_endpoint(&relay), Some((13, 12)));
    relay.facing_angle = 90;
    assert_eq!(battle_throw_unchecked_endpoint(&relay), Some((18, 7)));
    relay.facing_angle = -180;
    assert_eq!(battle_throw_unchecked_endpoint(&relay), Some((13, 2)));
    relay.facing_angle = -90;
    assert_eq!(battle_throw_unchecked_endpoint(&relay), Some((8, 7)));
}

#[test]
fn deploy_unit_description_exposes_selection_and_availability() {
    assert_eq!(
        format_battle_deploy_unit_description(
            "Killia",
            Some("Wanderer"),
            2,
            5,
            true,
            3,
            70,
            70,
            24,
            24,
        ),
        "Ally Killia. Unavailable. Class Wanderer. Level 3. HP 70 of 70. SP 24 of 24. 2 of 5."
    );
}

#[test]
fn battle_command_help_maps_every_known_command_variant() {
    let cases = [
        (0, "Choose where to move character.", "Move"),
        (
            1,
            "Choose target to perform attack. (;027; / to switch hands.)",
            "Attack",
        ),
        (2, "Use character's skill.", "Special Skill"),
        (3, "Choose target to lift.", "Lift"),
        (3, "Throw lifted character.", "Throw"),
        (
            3,
            "Become the selected unit's weapon. (;066; / to switch category.)",
            "Magichange",
        ),
        (4, "Character will defend.", "Defend"),
        (5, "Character will use an item.", "Item"),
        (
            6,
            "Summon your Netherworld and fight the enemy's.",
            "Netherworld",
        ),
        (
            6,
            "Activate a strong skill once during Revenge Mode.",
            "Overload",
        ),
        (7, "Change character's equipment.", "Equipment"),
        (8, "Check character's stats.", "Status"),
    ];

    for (selected, help, expected) in cases {
        assert_eq!(
            battle_command_accessible_label(selected, help),
            Some(expected)
        );
    }
    assert_eq!(battle_command_accessible_label(3, ""), None);
    assert!(!battle_command_availability_is_unavailable(None));
    assert!(!battle_command_availability_is_unavailable(Some(1)));
    assert!(battle_command_availability_is_unavailable(Some(0)));
    assert_eq!(format_battle_command_selection("Attack", false), "Attack");
    assert_eq!(
        format_attack_command(
            Some("Common Sword"),
            Some("Rubber Gloves"),
            Some("J"),
            false
        ),
        "Attack with Common Sword. J switches to Rubber Gloves."
    );
    assert_eq!(
        format_attack_command(Some("Common Sword"), Some("Rubber Gloves"), None, true),
        "Attack with Common Sword. Unavailable. Sub weapon Rubber Gloves."
    );
    assert_eq!(
        format_attack_command(None, None, Some("J"), false),
        "Attack, no weapon."
    );
    assert_eq!(
        format_weapon_switch(Some("Rubber Gloves"), false),
        "Switched to Rubber Gloves."
    );
    assert_eq!(
        format_weapon_switch(None, true),
        "Switched to no weapon. Attack unavailable."
    );
    assert_eq!(
        format_battle_command_selection("Attack", true),
        "Attack. Unavailable."
    );
    let overload_help = "Activate a strong skill once during Revenge Mode.";
    assert_eq!(
        battle_command_target_context(6, overload_help, false),
        Some(BattleTargetContext::Overload)
    );
    assert_eq!(battle_command_target_context(6, overload_help, true), None);
}

#[test]
fn battle_main_menu_names_every_entry_in_any_language() {
    let cases = [
        (0, "Commence assigned actions.", "Execute"),
        (1, "End your turn.", "End Turn"),
        (2, "\u{FF1F}\u{FF1F}\u{FF1F}\u{FF1F}", "Locked option"),
        (2, "", "Locked option"),
        (
            2,
            "Take a look at the current Netherworld.",
            "Netherworld. Take a look at the current Netherworld.",
        ),
        (3, "View units on map.", "Character List"),
        (4, "Afficher les bonus.", "Bonus List"),
        (5, "Displays useful battle techniques.", "Help"),
        (6, "Finish battle on this map.", "Give Up"),
        (7, "", "Settings"),
    ];
    for (selected, help, expected) in cases {
        assert_eq!(
            battle_main_menu_accessible_label(selected, help).as_deref(),
            Some(expected)
        );
    }
    assert_eq!(battle_main_menu_accessible_label(8, ""), None);
    assert_eq!(battle_main_menu_accessible_label(-1, ""), None);
}

#[test]
fn battle_skill_selection_exposes_position_cost_and_description() {
    assert_eq!(
        format_battle_skill_selection(
            "Heal",
            "Heal:%sRestore the target's HP. (Level 1)",
            0,
            3,
            4,
            19,
            false,
        )
        .as_deref(),
        Some("Heal, 1 of 3. Costs 4 SP. Restore the target's HP. (Level 1).")
    );
    assert_eq!(battle_language_candidates(3), [3, 1, 0]);
    assert_eq!(battle_language_candidates(1), [1, usize::MAX, 0]);
}

#[test]
fn battle_skill_selection_exposes_unavailable_and_remaining_sp() {
    assert_eq!(
        format_battle_skill_selection("Fire", "Magic: Deals fire damage.", 1, 2, 18, 9, true,)
            .as_deref(),
        Some("Fire, 2 of 2. Unavailable. Costs 18 SP. 9 SP available. Deals fire damage.")
    );
    assert_eq!(
        format_battle_skill_selection("Heal", "Use character's skill.", 0, 1, 4, 9, false,)
            .as_deref(),
        Some("Heal, 1 of 1. Costs 4 SP.")
    );
    assert_eq!(
        format_battle_skill_selection("", "Magic: Missing name.", 0, 1, 4, 9, false),
        None
    );
}

#[test]
fn battle_skill_range_type_entry_identifies_shape_and_casting_range() {
    assert_eq!(
        format_battle_skill_range_type_selection(0, 1, 1, true, true).as_deref(),
        Some("Select range type. 1 of 1. Single panel. Casting range 1 panel.")
    );
    assert_eq!(
        format_battle_skill_range_type_selection(7, 9, 4, true, true).as_deref(),
        Some(
            "Select range type. 8 of 9. Eight-panel ring with the center excluded. Casting range 4 panels."
        )
    );
}

#[test]
fn battle_skill_range_type_changes_are_concise_and_validated() {
    assert_eq!(
        format_battle_skill_range_type_selection(4, 9, 3, false, false).as_deref(),
        Some("5 of 9. Five-panel cross.")
    );
    assert_eq!(
        format_battle_skill_range_type_selection(1, 1, 3, false, false),
        None
    );
    assert_eq!(
        format_battle_skill_range_type_selection(0, 10, 3, false, false),
        None
    );
    assert_eq!(
        format_battle_skill_range_type_selection(0, 1, 0, false, false),
        None
    );
}

fn attack_map_fixture(pattern_id: u32) -> BattleAttackMapPattern {
    let data = database_file("AttackMap.dat");
    let record_count = u16::from_le_bytes(data[0..2].try_into().unwrap()) as usize;
    let coordinate_count = u16::from_le_bytes(data[2..4].try_into().unwrap()) as usize;
    let records_end = 4 + record_count * BATTLE_ATTACK_MAP_RECORD_STRIDE;
    battle_attack_map_pattern_from_tables(
        record_count,
        coordinate_count,
        &data[4..records_end],
        &data[records_end..],
        pattern_id,
    )
    .unwrap_or_else(|| panic!("AttackMap pattern {pattern_id}"))
}

#[test]
fn footprint_explorer_exposes_affected_and_unaffected_diamond_panels() {
    let pattern = attack_map_fixture(12001);
    let mut grid =
        battle_footprint_explorer_grid(&pattern, 0, 10, 10).expect("Demon's Solace explorer grid");

    assert_eq!(grid.affected_panels.len(), 12);
    assert_eq!(
        (
            grid.minimum_x,
            grid.maximum_x,
            grid.minimum_y,
            grid.maximum_y
        ),
        (7, 13, 7, 13)
    );
    assert_eq!(
        format_battle_footprint_explorer_cell(&grid),
        "Anchor, tile 10, 10. Not affected."
    );

    assert!(battle_footprint_explorer_move(
        &mut grid,
        BattleFootprintExplorerDirection::IncreaseX
    ));
    assert_eq!(
        format_battle_footprint_explorer_cell(&grid),
        "Tile 11, 10. X plus 1, Y zero from anchor. Affected."
    );
    assert!(battle_footprint_explorer_move(
        &mut grid,
        BattleFootprintExplorerDirection::IncreaseY
    ));
    assert!(battle_footprint_explorer_current_panel_is_affected(&grid));
    assert!(battle_footprint_explorer_move(
        &mut grid,
        BattleFootprintExplorerDirection::IncreaseX
    ));
    assert_eq!((grid.cursor_x, grid.cursor_y), (12, 11));
    assert!(!battle_footprint_explorer_current_panel_is_affected(&grid));

    assert!(battle_footprint_explorer_return_to_anchor(&mut grid));
    assert!(!battle_footprint_explorer_return_to_anchor(&mut grid));
}

#[test]
fn footprint_explorer_uses_the_same_four_attack_map_rotations() {
    let pattern = attack_map_fixture(3000);
    let expected = [
        vec![(6, 9), (6, 10), (6, 11)],
        vec![(7, 8), (8, 8), (9, 8)],
        vec![(6, 5), (6, 6), (6, 7)],
        vec![(3, 8), (4, 8), (5, 8)],
    ];

    for (orientation, affected_panels) in expected.into_iter().enumerate() {
        let grid = battle_footprint_explorer_grid(&pattern, orientation as u8, 6, 8)
            .expect("Blade Rush explorer grid");
        assert_eq!(grid.affected_panels, affected_panels);
    }
}

#[test]
fn footprint_explorer_clips_its_halo_to_the_real_battle_grid() {
    let pattern = attack_map_fixture(12001);
    let grid =
        battle_footprint_explorer_grid(&pattern, 0, 0, 0).expect("edge-clipped explorer grid");

    assert_eq!(grid.affected_panels.len(), 5);
    assert_eq!(
        (
            grid.minimum_x,
            grid.maximum_x,
            grid.minimum_y,
            grid.maximum_y
        ),
        (0, 3, 0, 3)
    );
    assert!(battle_footprint_explorer_grid(&pattern, 4, 0, 0).is_none());
    assert!(battle_footprint_explorer_grid(&pattern, 0, -1, 0).is_none());
}

#[test]
fn footprint_explorer_entry_defines_controls_and_modal_ownership() {
    let pattern = attack_map_fixture(12001);
    let grid =
        battle_footprint_explorer_grid(&pattern, 0, 10, 10).expect("Demon's Solace explorer grid");

    assert_eq!(
        format_battle_footprint_explorer_entry(&grid),
        "Footprint explorer. 12 affected panels. Anchor, tile 10, 10. Not affected. Game controls are paused. Use W, A, S, D, arrow keys, or the D-pad to explore. K or controller A returns to the anchor. L, Escape, F12, or controller B closes."
    );
}

#[test]
fn footprint_explorer_cell_distinguishes_occupants_from_resolved_targets() {
    let pattern = attack_map_fixture(12001);
    let mut grid =
        battle_footprint_explorer_grid(&pattern, 0, 10, 10).expect("Demon's Solace explorer grid");
    assert!(battle_footprint_explorer_move(
        &mut grid,
        BattleFootprintExplorerDirection::IncreaseX
    ));

    assert_eq!(
        format_battle_footprint_explorer_cell_with_occupants(
            &grid,
            &[
                BattleFootprintExplorerOccupant {
                    label: "Enemy Prinny".to_string(),
                    resolved_target: Some(true),
                },
                BattleFootprintExplorerOccupant {
                    label: "Ally Killia".to_string(),
                    resolved_target: Some(false),
                },
                BattleFootprintExplorerOccupant {
                    label: "Map object Geo Symbol".to_string(),
                    resolved_target: None,
                },
            ]
        ),
        "Tile 11, 10. X plus 1, Y zero from anchor. Affected. Resolved target: Enemy Prinny. Contains Ally Killia; not a resolved target. Contains Map object Geo Symbol."
    );
    assert_eq!(
        format_battle_footprint_explorer_cell_with_occupants(&grid, &[]),
        "Tile 11, 10. X plus 1, Y zero from anchor. Affected. Empty."
    );
}

#[test]
fn footprint_explorer_input_matches_the_proven_battle_axes() {
    assert_eq!(
        battle_footprint_explorer_input_directions(input_mask("W")),
        vec![BattleFootprintExplorerDirection::IncreaseY]
    );
    assert_eq!(
        battle_footprint_explorer_input_directions(input_mask("Down")),
        vec![BattleFootprintExplorerDirection::DecreaseY]
    );
    assert_eq!(
        battle_footprint_explorer_input_directions(input_mask("GamepadDpadLeft")),
        vec![BattleFootprintExplorerDirection::DecreaseX]
    );
    assert_eq!(
        battle_footprint_explorer_input_directions(input_mask("Right")),
        vec![BattleFootprintExplorerDirection::IncreaseX]
    );
    assert_eq!(
        battle_footprint_explorer_input_directions(input_mask("W") | input_mask("Up")),
        vec![BattleFootprintExplorerDirection::IncreaseY]
    );
    assert_eq!(
        battle_footprint_explorer_input_directions(input_mask("W") | input_mask("D")).len(),
        2
    );
    assert!(battle_footprint_explorer_confirm_pressed(input_mask(
        "GamepadA"
    )));
    assert!(battle_footprint_explorer_confirm_pressed(input_mask("K")));
    assert!(battle_footprint_explorer_cancel_pressed(input_mask(
        "Escape"
    )));
    assert!(battle_footprint_explorer_cancel_pressed(input_mask("L")));
}

#[test]
fn footprint_explorer_lifecycle_rejects_every_stale_runtime_identity() {
    let pattern = attack_map_fixture(3000);
    let grid = battle_footprint_explorer_grid(&pattern, 3, 6, 8).expect("Blade Rush explorer grid");
    let state = BattleFootprintExplorerState {
        manager: 0x1234_0000,
        target_context: Some(BattleTargetContext::SpecialSkill),
        resolved_target_slots: Some(vec![2, 5]),
        grid,
    };
    let matches = |scene_kind, manager, manager_kind, cursor, pattern_id, orientation, valid| {
        battle_footprint_explorer_state_matches_runtime(
            &state,
            scene_kind,
            manager,
            manager_kind,
            cursor,
            pattern_id,
            orientation,
            valid,
        )
    };

    assert!(matches(
        1,
        state.manager,
        BATTLE_SKILL_TARGET_MANAGER_KIND,
        Some((6, 8)),
        Some(3000),
        Some(3),
        true
    ));
    assert!(!matches(
        0,
        state.manager,
        BATTLE_SKILL_TARGET_MANAGER_KIND,
        Some((6, 8)),
        Some(3000),
        Some(3),
        true
    ));
    assert!(!matches(
        1,
        state.manager + 1,
        BATTLE_SKILL_TARGET_MANAGER_KIND,
        Some((6, 8)),
        Some(3000),
        Some(3),
        true
    ));
    assert!(!matches(
        1,
        state.manager,
        BATTLE_SKILL_TARGET_MANAGER_KIND,
        Some((7, 8)),
        Some(3000),
        Some(3),
        true
    ));
    assert!(!matches(
        1,
        state.manager,
        BATTLE_SKILL_TARGET_MANAGER_KIND,
        Some((6, 8)),
        Some(3001),
        Some(3),
        true
    ));
    assert!(!matches(
        1,
        state.manager,
        BATTLE_SKILL_TARGET_MANAGER_KIND,
        Some((6, 8)),
        Some(3000),
        Some(3),
        false
    ));
}

#[test]
fn footprint_explorer_release_handshake_never_exposes_a_held_input() {
    assert!(!battle_footprint_explorer_should_suppress_game_input(
        false, false
    ));
    assert!(battle_footprint_explorer_should_suppress_game_input(
        true, false
    ));
    assert!(battle_footprint_explorer_should_suppress_game_input(
        false, true
    ));

    assert!(!battle_footprint_explorer_release_can_finish(
        101, 102, 0, false
    ));
    assert!(!battle_footprint_explorer_release_can_finish(
        102,
        102,
        input_mask("GamepadB"),
        false
    ));
    assert!(!battle_footprint_explorer_release_can_finish(
        102, 102, 0, true
    ));
    assert!(battle_footprint_explorer_release_can_finish(
        102, 102, 0, false
    ));
}

fn assert_attack_map_description_has_placement(pattern_id: u32) -> String {
    let pattern = attack_map_fixture(pattern_id);
    let description = format_battle_attack_map_shape(&pattern)
        .unwrap_or_else(|| panic!("AttackMap {pattern_id} has no description"));
    assert!(
        description.ends_with("; anchor included") || description.ends_with("; anchor excluded"),
        "AttackMap {pattern_id}: {description}"
    );
    assert!(
        !description.contains("-panel area, "),
        "AttackMap {pattern_id} retained the old bounds-only fallback: {description}"
    );
    assert!(
        !description.contains(" square; anchor") && !description.contains(" rectangle; anchor"),
        "AttackMap {pattern_id} names a rectangle without placing it: {description}"
    );
    description
}

#[test]
fn blade_rush_uses_its_fixed_attack_map_shape_in_every_orientation() {
    let pattern = attack_map_fixture(3000);

    assert_eq!(pattern.id, 3000);
    assert!(pattern.rotatable);
    assert!(pattern.cells.iter().all(|cell| cell.cell_type == 1));
    assert_eq!(
        format_battle_attack_map_shape(&pattern).as_deref(),
        Some(
            "Three-panel line, one through three grid steps in the selected direction; anchor excluded"
        )
    );
    assert_eq!(
        battle_attack_map_absolute_cells(&pattern, 0, 6, 8),
        vec![(6, 9), (6, 10), (6, 11)]
    );
    assert_eq!(
        battle_attack_map_absolute_cells(&pattern, 1, 6, 8),
        vec![(7, 8), (8, 8), (9, 8)]
    );
    assert_eq!(
        battle_attack_map_absolute_cells(&pattern, 2, 6, 8),
        vec![(6, 7), (6, 6), (6, 5)]
    );
    assert_eq!(
        battle_attack_map_absolute_cells(&pattern, 3, 6, 8),
        vec![(5, 8), (4, 8), (3, 8)]
    );
}

#[test]
fn excavation_skips_the_adjacent_row_and_places_three_panels_two_panels_away() {
    let pattern = attack_map_fixture(3004);

    assert_eq!(pattern.id, 3004);
    assert!(pattern.rotatable);
    assert_eq!(
        format_battle_attack_map_shape(&pattern).as_deref(),
        Some("Three panels: the panel two spaces in the selected direction, plus one immediately on each side; anchor-adjacent panel skipped; anchor excluded")
    );
    let orientations = [
        vec![(6, 7), (5, 7), (7, 7)],
        vec![(8, 5), (8, 6), (8, 4)],
        vec![(6, 3), (7, 3), (5, 3)],
        vec![(4, 5), (4, 4), (4, 6)],
    ];
    for (orientation, expected) in orientations.into_iter().enumerate() {
        let panels = battle_attack_map_absolute_cells(&pattern, orientation as u8, 6, 5);
        assert_eq!(panels, expected);
        assert!(!panels.contains(&(7, 5)));
    }
}

#[test]
fn demons_solace_uses_a_radius_two_diamond_that_excludes_the_caster() {
    let pattern = attack_map_fixture(12001);

    assert_eq!(pattern.id, 12001);
    assert!(!pattern.rotatable);
    assert!(pattern.cells.iter().all(|cell| cell.cell_type == 1));
    assert_eq!(
        format_battle_attack_map_shape(&pattern).as_deref(),
        Some("12-panel diamond within two grid steps of the anchor; anchor excluded")
    );
    let panels = battle_attack_map_absolute_cells(&pattern, 0, 9, 14);
    assert_eq!(panels.len(), 12);
    assert!(!panels.contains(&(9, 14)));
    assert!(panels.contains(&(10, 15)));
    assert!(panels.contains(&(11, 14)));
    assert!(!panels.contains(&(11, 15)));
}

#[test]
fn fixed_attack_maps_describe_both_topology_and_placement() {
    let cases = [
        (1, "Single panel; anchor included"),
        (
            5,
            "Five-panel cross extending one grid step from the anchor; anchor included",
        ),
        (
            1001,
            "Single panel one grid step in the selected direction; anchor excluded",
        ),
        (
            1002,
            "Single panel two grid steps in the selected direction; anchor excluded",
        ),
        (
            1004,
            "Single panel four grid steps in the selected direction; anchor excluded",
        ),
        (
            3002,
            "Three-panel line, three through five grid steps in the selected direction; anchor excluded",
        ),
        (
            3008,
            "Three-panel row through the anchor, extending one side step each way; anchor included",
        ),
        (
            3010,
            "Three-panel forward fork: the anchor and both forward diagonals; forward-adjacent panel skipped; anchor included",
        ),
        (
            4002,
            "Four-panel widening wedge: center panel one grid step in the selected direction, then a centered three-panel row two grid steps in the selected direction; anchor excluded",
        ),
        (
            4003,
            "Four-panel cross extending one grid step from the anchor; anchor excluded",
        ),
        (
            5006,
            "Five-panel diagonal X extending one diagonal step from the anchor; anchor included",
        ),
        (
            6006,
            "Six-panel three by two rectangle centered on the selected axis, spanning two through three grid steps in the selected direction; anchor excluded",
        ),
        (
            8003,
            "Eight-panel diamond ring exactly two grid steps from the anchor; anchor excluded",
        ),
        (
            9001,
            "Nine-panel three by three square centered on the selected axis, spanning one through three grid steps in the selected direction; anchor excluded",
        ),
        (
            9008,
            "Nine panels: the anchor plus the eight-panel diamond ring exactly two grid steps away; anchor included",
        ),
        (
            9009,
            "Nine-panel cross extending two grid steps from the anchor; anchor included",
        ),
        (
            9010,
            "Nine-panel diagonal X extending two diagonal steps from the anchor; anchor included",
        ),
        (
            12001,
            "12-panel diamond within two grid steps of the anchor; anchor excluded",
        ),
        (
            15002,
            "15-panel five by three rectangle centered on the selected axis, spanning one through three grid steps in the selected direction; anchor excluded",
        ),
    ];

    for (pattern_id, expected) in cases {
        let pattern = attack_map_fixture(pattern_id);
        assert_eq!(
            format_battle_attack_map_shape(&pattern).as_deref(),
            Some(expected),
            "AttackMap {pattern_id}"
        );
    }
}

#[test]
fn irregular_attack_maps_use_exact_directional_rows_instead_of_bounds() {
    let description = format_battle_attack_map_shape(&attack_map_fixture(7002))
        .expect("AttackMap 7002 description");

    assert!(description.starts_with("Seven-panel directional pattern:"));
    assert_eq!(description.matches(" located ").count(), 7);
    assert!(description.contains(
        "panel at side offset minus one located two grid steps in the selected direction"
    ));
    assert!(description.contains(
        "panel at side offset plus one located four grid steps in the selected direction"
    ));
    assert!(description.ends_with("; anchor excluded"));
    assert!(!description.contains("-panel area, "));
}

#[test]
fn every_fixed_skill_attack_map_avoids_lossy_bounds_only_wording() {
    const MAGIC_RECORD_STRIDE: usize = 0x474;
    const MAGIC_ATTACK_MAP_ID_OFFSET: usize = 0x438;

    let magic = database_file("magic.dat");
    let magic_record_count = u32::from_le_bytes(magic[0..4].try_into().unwrap()) as usize;
    assert_eq!(magic_record_count, 583);
    assert_eq!(magic.len(), 4 + magic_record_count * MAGIC_RECORD_STRIDE);

    let mut fixed_skill_records = 0usize;
    let mut fixed_map_ids = HashSet::new();
    for index in 0..magic_record_count {
        let offset = 4 + index * MAGIC_RECORD_STRIDE + MAGIC_ATTACK_MAP_ID_OFFSET;
        let pattern_id = u16::from_le_bytes(magic[offset..offset + 2].try_into().unwrap()) as u32;
        if pattern_id == 0 {
            continue;
        }
        fixed_skill_records += 1;
        fixed_map_ids.insert(pattern_id);
        assert_attack_map_description_has_placement(pattern_id);
    }

    assert_eq!(fixed_skill_records, 522);
    assert_eq!(fixed_map_ids.len(), 82);
}

#[test]
fn every_attack_map_record_has_a_placed_or_exact_description() {
    let data = database_file("AttackMap.dat");
    let record_count = u16::from_le_bytes(data[0..2].try_into().unwrap()) as usize;
    let coordinate_count = u16::from_le_bytes(data[2..4].try_into().unwrap()) as usize;
    assert_eq!(record_count, 240);
    assert_eq!(coordinate_count, 1_599);
    assert_eq!(
        data.len(),
        4 + record_count * BATTLE_ATTACK_MAP_RECORD_STRIDE
            + coordinate_count * BATTLE_ATTACK_MAP_COORDINATE_STRIDE
            + 3
    );

    let mut pattern_ids = HashSet::new();
    for index in 0..record_count {
        let offset = 4 + index * BATTLE_ATTACK_MAP_RECORD_STRIDE;
        let pattern_id = u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap());
        assert!(
            pattern_ids.insert(pattern_id),
            "duplicate AttackMap {pattern_id}"
        );
        assert_attack_map_description_has_placement(pattern_id);
    }
    assert_eq!(pattern_ids.len(), record_count);
}

#[test]
fn skill_status_follows_the_current_reasons_instead_of_old_text() {
    use BattleSkillAim::{Accepted, Message, Quiet};
    const FIRE: i32 = 1001;
    const TOWER_LASER: i32 = 953;
    const OUT_OF_RANGE: u32 = 0x2E98;
    const NO_TARGET: u32 = 0x2EA2;
    // Tower Laser aimed at an enemy, right after an unusable tile.
    assert_eq!(battle_skill_aim(0, 1, TOWER_LASER), Quiet);
    // Somebody is targeted, so an older reason no longer matters.
    assert_eq!(battle_skill_aim(1, 1, FIRE), Quiet);
    // Tower Move, Throw and Release go to an empty tile.
    for skill in [955, 957, 959] {
        assert_eq!(battle_skill_aim(0, 0, skill), Accepted);
        assert_eq!(battle_skill_aim(1, 0, skill), Message(OUT_OF_RANGE));
        assert_eq!(battle_skill_aim(1 << 15, 0, skill), Message(0x2F05));
    }
    assert_eq!(battle_skill_aim(1, 0, FIRE), Message(OUT_OF_RANGE));
    assert_eq!(battle_skill_aim(1 << 2, 0, FIRE), Message(0x2E9A));
    assert_eq!(battle_skill_aim(1 << 9, 0, FIRE), Message(NO_TARGET));
    assert_eq!(battle_skill_aim(0, 0, FIRE), Message(NO_TARGET));
    // The first reason wins, as on screen.
    assert_eq!(battle_skill_aim(0b1001, 0, FIRE), Message(OUT_OF_RANGE));
    assert_eq!(battle_skill_aim(1 << 14, 2, FIRE), Message(0x2EA3));
}

#[test]
fn resolved_skill_targets_override_only_the_stale_generic_status() {
    assert_eq!(
        reconcile_battle_skill_target_status("No target.", Some(&[3, 7])),
        ""
    );
    assert_eq!(
        reconcile_battle_skill_target_status("Ally unit in range.", Some(&[3, 7])),
        ""
    );
    assert_eq!(
        reconcile_battle_skill_target_status("No target.", Some(&[])),
        "No valid targets in the area."
    );
    assert_eq!(
        reconcile_battle_skill_target_status("Out of range.", Some(&[3, 7])),
        "Out of range."
    );
    assert_eq!(
        reconcile_battle_skill_target_status("No target.", None),
        "No target."
    );
    assert_eq!(
        format_battle_targeting_announcement(
            BATTLE_SKILL_TARGET_MANAGER_KIND,
            Some(BattleTargetContext::SpecialSkill),
            "Three-panel line; anchor excluded",
            "Tile 6, 8. Anchor: Ally Killia. Affects Enemy Panther.",
            "",
            0,
            None,
            true,
            true,
        ),
        "Special Skill range. Three-panel line; anchor excluded. Tile 6, 8. Anchor: Ally Killia. Affects Enemy Panther."
    );
}

#[test]
fn hub_interactable_aliases_replace_unlocalized_catalog_names() {
    let catalog = town_destination_catalog();
    let destination = |event_id, character_id| {
        catalog
            .iter()
            .find(|destination| {
                destination.shop_type == event_id && destination.character_id == character_id
            })
            .expect("aliased destination should exist")
    };

    assert_eq!(
        hub_destination_accessible_name(destination(2_110_000, 3102)),
        "Resident Prinny 1"
    );
    assert_eq!(
        hub_destination_accessible_name(destination(2_110_250, 40)),
        "Seraphina"
    );
    assert_eq!(
        hub_destination_accessible_name(destination(2_023_000, 3030)),
        "Captain"
    );
    assert_eq!(
        hub_destination_accessible_name(&catalog[0]),
        "Dimension Guide"
    );
}

#[test]
fn town_record_copy_requires_the_record_identity_prefix() {
    let records = vec![TownRuntimeRecord {
        index: 0,
        id: 0,
        character_id: 3001,
        level: 30,
        x: -180,
        y: 282,
        name: "Dimension Guide".to_string(),
    }];
    let mut buffer = vec![0u8; 32];
    buffer[4..8].copy_from_slice(&0i32.to_le_bytes());
    buffer[8..12].copy_from_slice(&3001i32.to_le_bytes());
    buffer[12..16].copy_from_slice(&30i32.to_le_bytes());
    buffer[16..20].copy_from_slice(&(-180i32).to_le_bytes());
    buffer[20..24].copy_from_slice(&282i32.to_le_bytes());

    assert_eq!(town_record_copy_at(&buffer, 16, &[0], &records), Some(0));
    buffer[12..16].copy_from_slice(&31i32.to_le_bytes());
    assert_eq!(town_record_copy_at(&buffer, 16, &[0], &records), None);
}

#[test]
fn nearest_town_destinations_orders_by_distance() {
    let nearest = nearest_town_destinations(-165, 339, 3);
    assert_eq!(nearest[0].name_en, "Netherworld Hospital");
    assert_eq!(nearest[0].x, -165);
    assert_eq!(nearest[0].y, 339);
    assert_eq!(nearest.len(), 3);
}

#[test]
fn hub_position_scoring_prefers_stable_independent_axes() {
    let scalar = |address, first_net, first_abs, second_net, second_abs, idle| HubTrackedScalar {
        encoding: HubPositionScalarEncoding::Float32,
        address,
        value: 0.0,
        first_net,
        first_abs,
        idle_before_abs: idle,
        second_net,
        second_abs,
        idle_after_abs: idle,
        invalid_samples: 0,
    };
    let candidates = vec![
        scalar(0x10000, 20.0, 20.0, 0.0, 0.0, 0.01),
        scalar(0x10004, 0.0, 0.0, 0.0, 0.0, 0.01),
        scalar(0x10008, 0.0, 0.0, 18.0, 18.0, 0.01),
        scalar(0x20000, 200.0, 200.0, 190.0, 190.0, 80.0),
        scalar(0x20004, 0.0, 0.0, 0.0, 0.0, 80.0),
        scalar(0x20008, 0.0, 0.0, 0.0, 0.0, 80.0),
    ];

    let scores = score_hub_position_vectors(&candidates);
    assert_eq!(
        scores.first().map(|score| score.start_address),
        Some(0x10000)
    );
    assert_eq!(scores.len(), 1);
    assert!(scores[0].orthogonality > 0.99);
}

#[test]
fn hub_integer_position_filter_accepts_town_coordinate_shape() {
    assert!(is_plausible_hub_integer_position_sample([-165, 339, 0]));
    assert!(!is_plausible_hub_integer_position_sample([1, 2, 3]));
    assert!(!is_plausible_hub_integer_position_sample([
        -165, 339, 50_000
    ]));
}

fn put_dialogue_row(buffer: &mut [u8], offset: usize, text: &str) {
    let bytes = text.as_bytes();
    buffer[offset..offset + bytes.len()].copy_from_slice(bytes);
    buffer[offset + bytes.len()] = 0;
}

#[test]
fn lookup_relative_window_covers_all_observed_dialogue_slots() {
    let observations = [
        (0x2BA2_F41E_124usize, 0x2BA2_D61E_3D2usize),
        (0x28C9_E01A_304usize, 0x28C9_C20F_3D2usize),
        (0x1700_D827_D84usize, 0x1700_BA33_432usize),
        (0x15AD_F73F_164usize, 0x15AD_D93F_3D2usize),
    ];

    for (lookup_base, slot) in observations {
        let window_base = runtime_dialogue_window_base(lookup_base).unwrap();
        assert!(slot >= window_base);
        assert!(slot < window_base + DIALOGUE_RUNTIME_WINDOW_SIZE);
    }
}

#[test]
fn discovers_runtime_dialogue_without_an_address_suffix() {
    let window_base = 0x5000_0000usize;
    let slot_offset = 0x432usize;
    let mut buffer = vec![0u8; 0x2000];
    put_dialogue_row(&mut buffer, slot_offset - 0x200, "Seraphina");
    put_dialogue_row(
        &mut buffer,
        slot_offset,
        "Welcome to my pocket Netherworld, Sir Killia.",
    );
    put_dialogue_row(
        &mut buffer,
        slot_offset + DIALOGUE_LINE_STRIDE,
        "You can walk around in here by using the",
    );
    put_dialogue_row(
        &mut buffer,
        slot_offset + DIALOGUE_LINE_STRIDE * 2,
        "movement controls.",
    );

    let candidates = collect_runtime_dialogue_candidates(&buffer, window_base);
    let candidate = candidates
        .iter()
        .find(|candidate| candidate.address == window_base + slot_offset)
        .expect("dialogue slot should be found at its actual byte offset");
    assert!(candidate.score >= 700);
    assert!(candidate
        .message
        .starts_with("Welcome to my pocket Netherworld"));
}

#[test]
fn dialogue_auto_discovery_stops_only_after_an_owned_live_change() {
    assert!(!dialogue_auto_discovery_due(
        50_000, true, true, 0, 49_000, 30
    ));
    assert!(!dialogue_auto_discovery_due(
        50_000, true, true, 49_900, 49_950, 30
    ));
    assert!(dialogue_auto_discovery_due(
        50_000, true, true, 49_900, 49_800, 30
    ));
    assert!(dialogue_auto_discovery_due(
        50_000, true, true, 49_900, 0, 49_980
    ));
}

#[test]
fn localized_runtime_dialogue_accepts_utf8_but_the_global_scan_stays_strict() {
    let first: String = [
        'V', 'o', 'u', 's', ' ', 'p', 'o', 'u', 'v', 'e', 'z', ' ', 'é', 'c', 'o', 'u', 't', 'e',
        'r', ' ', 'c', 'e', ' ', 'd', 'i', 'a', 'l', 'o', 'g', 'u', 'e', '.',
    ]
    .iter()
    .copied()
    .collect();
    let second: String = [
        'A', 'p', 'p', 'u', 'y', 'e', 'z', ' ', 'p', 'o', 'u', 'r', ' ', 'c', 'o', 'n', 't', 'i',
        'n', 'u', 'e', 'r', '.',
    ]
    .iter()
    .copied()
    .collect();
    let window_base = 0x5000_0000usize;
    let slot_offset = 0x432usize;
    let mut buffer = vec![0u8; 0x2000];
    put_dialogue_row(&mut buffer, slot_offset, &first);
    put_dialogue_row(&mut buffer, slot_offset + DIALOGUE_LINE_STRIDE, &second);

    let candidates = collect_runtime_dialogue_candidates(&buffer, window_base);
    assert!(candidates
        .iter()
        .any(|candidate| candidate.address == window_base + slot_offset));
    assert!(
        read_dialogue_line_group(&buffer, slot_offset, DIALOGUE_LINE_STRIDE, 96, false,).is_some()
    );
    assert!(
        read_dialogue_line_group(&buffer, slot_offset, DIALOGUE_LINE_STRIDE, 96, true,).is_none()
    );
    assert_eq!(
        read_active_dialogue_row(&buffer, slot_offset, DIALOGUE_LINE_STRIDE),
        first
    );
}

#[test]
fn non_english_archive_candidate_requires_a_changed_runtime_slot() {
    let address = 0x5000_0432usize;
    let message: String = [
        'V', 'o', 'u', 's', ' ', 'p', 'o', 'u', 'v', 'e', 'z', ' ', 'c', 'o', 'n', 't', 'i', 'n',
        'u', 'e', 'r', '.',
    ]
    .iter()
    .copied()
    .collect();
    let original = DialogueDiscoveryCandidate {
        address,
        score: 500,
        marker_score: 320,
        script_resolved: true,
        message: message.clone(),
    };
    assert!(select_dialogue_discovery_candidate(
        std::slice::from_ref(&original),
        &[],
        0,
        false,
        false,
    )
    .is_none());

    let previous = vec![(address, hash_text(&message))];
    let mut changed = original;
    changed.message.push('!');
    assert_eq!(
        select_dialogue_discovery_candidate(&[changed], &previous, 0, true, false,)
            .map(|selection| selection.1),
        Some("initial-script")
    );
}

#[test]
fn script_dialogue_archive_resolves_every_shipped_language() {
    for probe in &dialogue_index().probes {
        let probe = probe.as_deref().expect("a message in every language");
        assert_eq!(expand_exact_script_dialogue_message(probe), Some(probe));
        assert_eq!(
            strictly_resolved_script_dialogue(&[probe.to_string()]).as_deref(),
            Some(probe)
        );
    }
}

#[test]
fn captured_french_shop_dialogue_has_strict_archive_ownership() {
    let rows = vec![
        "Vous trouverez ici aussi des chaussures pour la vitesse ou le saut,".to_string(),
        "ainsi que des lunettes pour la pr\u{00E9}cision. Bonnes courses.".to_string(),
    ];
    assert_eq!(
        strictly_resolved_script_dialogue(&rows).as_deref(),
        Some(
            "Vous trouverez ici aussi des chaussures pour la vitesse ou le saut, ainsi que des lunettes pour la pr\u{00E9}cision. Bonnes courses."
        )
    );
    let window_base = 0x5000_0000usize;
    let slot_offset = 0x432usize;
    let mut buffer = vec![0u8; 0x2000];
    put_dialogue_row(&mut buffer, slot_offset, &rows[0]);
    put_dialogue_row(&mut buffer, slot_offset + DIALOGUE_LINE_STRIDE, &rows[1]);
    let candidates = collect_runtime_dialogue_candidates(&buffer, window_base);
    assert!(candidates.iter().any(|candidate| {
        candidate.address == window_base + slot_offset && candidate.script_resolved
    }));
    let mut rows_with_stale_tail = rows;
    rows_with_stale_tail.push("Unrelated retained control text".to_string());
    assert!(strictly_resolved_script_dialogue(&rows_with_stale_tail).is_none());
    assert!(dialogue_lines_have_strict_script_evidence(
        &rows_with_stale_tail
    ));
    assert!(strictly_resolved_script_dialogue(&[
        "About demon character weapons".to_string(),
        "Weapon Mastery".to_string(),
        "Exit".to_string(),
    ])
    .is_none());
}

#[test]
fn dialogue_auto_discovery_uses_one_initial_baseline_then_a_slow_fallback() {
    assert!(!dialogue_auto_discovery_due(29, false, false, 0, 0, 0));
    assert!(dialogue_auto_discovery_due(30, false, false, 0, 0, 0));
    assert!(!dialogue_auto_discovery_due(629, false, true, 0, 0, 30));
    assert!(dialogue_auto_discovery_due(630, false, true, 0, 0, 30));
}

#[test]
fn dialogue_auto_discovery_services_input_without_rapid_advance_starvation() {
    assert!(!dialogue_auto_discovery_due(95, false, true, 90, 0, 30));
    assert!(dialogue_auto_discovery_due(96, false, true, 90, 0, 30));
    assert!(!dialogue_auto_discovery_due(96, false, true, 90, 0, 93));
    assert!(dialogue_auto_discovery_due(99, false, true, 90, 0, 93));
    assert!(dialogue_auto_discovery_due(210, false, true, 90, 0, 204));
    assert!(!dialogue_auto_discovery_due(211, false, true, 90, 0, 204));

    assert_eq!(dialogue_discovery_request_frame(0, 90), 90);
    assert_eq!(dialogue_discovery_request_frame(90, 94), 90);
    assert_eq!(dialogue_discovery_request_frame(0, 0), 1);
}

#[test]
fn switches_from_a_stale_slot_only_with_owned_dialogue_evidence() {
    let stale = DialogueDiscoveryCandidate {
        address: 0x10000,
        score: 900,
        marker_score: 320,
        script_resolved: true,
        message: "When you want to talk to the citizens.".to_string(),
    };
    let overlapping_row = DialogueDiscoveryCandidate {
        address: stale.address + DIALOGUE_LINE_STRIDE,
        score: 800,
        marker_score: 320,
        script_resolved: true,
        message: "A later row from the current dialogue.".to_string(),
    };
    let unowned = DialogueDiscoveryCandidate {
        address: 0x20000,
        score: 220,
        marker_score: 0,
        script_resolved: false,
        message: "This conversation belongs to another interface.".to_string(),
    };
    let previous = vec![(stale.address, hash_text(&stale.message))];
    let candidates = vec![stale, overlapping_row, unowned.clone()];

    assert_eq!(
        select_dialogue_discovery_candidate(&candidates, &previous, 0x10000, true, true),
        None
    );

    let mut owned = unowned;
    owned.script_resolved = true;
    let candidates = vec![owned];

    assert_eq!(
        select_dialogue_discovery_candidate(&candidates, &previous, 0x10000, true, true),
        Some((0x20000, "changed-script"))
    );
}

#[test]
fn generic_facility_help_requires_current_ui_ownership() {
    assert!(generic_facility_help_is_owned(
        FACILITY_SHOP,
        100,
        110,
        112,
        111,
        false,
        false,
        false,
    ));
    assert!(generic_facility_help_is_owned(
        FACILITY_SHOP,
        100,
        101,
        140,
        139,
        true,
        false,
        false,
    ));
    assert!(!generic_facility_help_is_owned(
        FACILITY_SHOP,
        100,
        99,
        112,
        111,
        true,
        false,
        false,
    ));
    assert!(!generic_facility_help_is_owned(
        FACILITY_NONE,
        100,
        110,
        112,
        111,
        false,
        false,
        false,
    ));
    assert!(!generic_facility_help_is_owned(
        FACILITY_SHOP,
        100,
        110,
        112,
        111,
        false,
        true,
        false,
    ));
    assert!(!generic_facility_help_is_owned(
        FACILITY_SHOP,
        100,
        110,
        112,
        111,
        false,
        false,
        true,
    ));
}

#[test]
fn battle_deploy_generic_list_matches_the_captured_subcontrol() {
    let controller = 0x10000usize;
    assert!(battle_deploy_list_control_matches(
        controller,
        controller + 0x130
    ));
    assert!(!battle_deploy_list_control_matches(
        controller,
        controller + 0x138
    ));
}

fn forecast_target(
    slot: i16,
    hit_chance: Option<u8>,
    delta: i64,
    resource: BattleForecastResource,
) -> BattleForecastTarget {
    BattleForecastTarget {
        slot,
        hit_chance,
        delta,
        resource,
        roll_state: 0,
        tile_x: 0,
        tile_y: 0,
        relation: 0,
        positional: 0,
        accuracy_modifier: 0,
        flags: [0; 16],
        max_hp: 1_000,
        current_hp: 1_000,
        max_sp: 100,
        current_sp: 100,
        character_id: 1,
    }
}

#[test]
fn battle_forecast_uses_the_materialized_target_row_hit_byte() {
    assert_eq!(
        BATTLE_FORECAST_CONTEXT_COPY_OFFSET
            + BATTLE_RESOLUTION_TARGET_ROWS_OFFSET
            + BATTLE_RESOLUTION_TARGET_HIT_CHANCE_OFFSET,
        0x89C85
    );
    assert!(BATTLE_RESOLUTION_TARGET_HIT_CHANCE_OFFSET < BATTLE_RESOLUTION_TARGET_ROW_STRIDE);
}

#[test]
fn battle_forecast_requires_the_current_authoritative_target_set() {
    let targets = vec![
        forecast_target(7, Some(85), 120, BattleForecastResource::Hp),
        forecast_target(3, Some(100), -40, BattleForecastResource::Hp),
    ];
    assert!(battle_forecast_targets_match(&[3, 7], &targets));
    assert!(battle_forecast_targets_match(&[7, 3, 7], &targets));
    assert!(!battle_forecast_targets_match(&[7], &targets));
    assert!(!battle_forecast_targets_match(&[3, 8], &targets));
    assert!(!battle_forecast_targets_match(&[], &targets));
}

#[test]
fn battle_forecast_selects_only_the_highlighted_normal_attack_alternative() {
    let targets = vec![
        forecast_target(7, Some(85), 120, BattleForecastResource::Hp),
        forecast_target(3, Some(100), 140, BattleForecastResource::Hp),
    ];
    assert_eq!(
        battle_forecast_targets_for_narration(
            &[3],
            &targets,
            BattleForecastTargetScope::SelectedActor,
        )
        .unwrap(),
        vec![targets[1].clone()]
    );
    assert!(battle_forecast_targets_for_narration(
        &[8],
        &targets,
        BattleForecastTargetScope::SelectedActor,
    )
    .is_none());
    assert!(battle_forecast_targets_for_narration(
        &[3, 7],
        &targets,
        BattleForecastTargetScope::SelectedActor,
    )
    .is_none());
    assert!(battle_forecast_targets_for_narration(
        &[3],
        &targets,
        BattleForecastTargetScope::ExactResolvedSet,
    )
    .is_none());
    assert_eq!(
        battle_forecast_targets_for_narration(
            &[3, 7],
            &targets,
            BattleForecastTargetScope::ExactResolvedSet,
        )
        .unwrap(),
        targets
    );
}

#[test]
fn battle_forecast_formats_damage_healing_and_sp_recovery() {
    let single = vec![(
        "Zombie".to_string(),
        forecast_target(7, Some(85), 1_234, BattleForecastResource::Hp),
    )];
    assert_eq!(
        format_battle_forecast_message(&single).as_deref(),
        Some("Forecast: Zombie, 85 percent hit, 1234 HP damage.")
    );

    let multiple = vec![
        (
            "Killia".to_string(),
            forecast_target(3, Some(100), -250, BattleForecastResource::Hp),
        ),
        (
            "Usalia".to_string(),
            forecast_target(4, None, -40, BattleForecastResource::Sp),
        ),
    ];
    assert_eq!(
        format_battle_forecast_message(&multiple).as_deref(),
        Some("Forecast: Killia, 100 percent hit, 250 HP healing; Usalia, 40 SP recovery.")
    );
}

#[test]
fn cheat_shop_values_preserve_their_visible_semantics() {
    assert_eq!(format_cheat_shop_value(Some(0), 125), "125 percent");
    assert_eq!(format_cheat_shop_value(Some(5), 12), "strength level 12");
    assert_eq!(format_cheat_shop_value(Some(6), 0), "Off");
    assert_eq!(format_cheat_shop_value(Some(23), 1), "On");
    assert_eq!(format_cheat_shop_value(None, 7), "setting 7");
}

#[test]
fn cheat_shop_speech_reports_page_value_help_and_concise_changes() {
    let snapshot = CheatShopSpeechSnapshot {
        root: 0x10000,
        state: CHEAT_SHOP_ADJUST_STATE,
        page: 1,
        control: 0x12000,
        selected: 2,
        count: 6,
        record: 0x20000,
        value_pointer: 0x30000,
        setting_index: Some(5),
        value: 8,
        label: "Enemy Strength".to_string(),
        description: "Adjust the enemies' strength".to_string(),
    };
    assert_eq!(
        format_cheat_shop_speech(None, &snapshot),
        "Enemy Strength, strength level 8, page 2 of 4, item 3 of 6. Adjust the enemies' strength."
    );

    let changed = CheatShopSpeechSnapshot {
        value: 9,
        ..snapshot.clone()
    };
    assert_eq!(
        format_cheat_shop_speech(Some(&snapshot), &changed),
        "strength level 9."
    );
}

#[test]
fn strategy_assembly_speech_reports_cost_affordability_and_help() {
    let snapshot = StrategyAssemblySpeechSnapshot {
        root: 0x10000,
        state: STRATEGY_ASSEMBLY_BILL_LIST_STATE,
        control: 0x20000,
        selected: 1,
        count: 12,
        record: 0x30000,
        record_id: 42,
        status_code: 3,
        label: "Pass Stronger Enemies".to_string(),
        description: "Raises enemy strength".to_string(),
        cost: 500,
        current_mana: Some(400),
    };
    assert_eq!(
        format_strategy_assembly_speech(None, &snapshot),
        "Pass Stronger Enemies, 2 of 12. Costs 500 Mana. 400 Mana available. Insufficient Mana. Raises enemy strength."
    );

    let changed = StrategyAssemblySpeechSnapshot {
        cost: 600,
        ..snapshot.clone()
    };
    assert_eq!(
        format_strategy_assembly_speech(Some(&snapshot), &changed),
        "Costs 600 Mana. 400 Mana available. Insufficient Mana."
    );

    let unavailable = StrategyAssemblySpeechSnapshot {
        selected: 2,
        record: 0x31000,
        label: "Unlock Something".to_string(),
        status_code: 4,
        cost: 100,
        current_mana: Some(400),
        ..snapshot
    };
    assert!(format_strategy_assembly_speech(None, &unavailable).contains("Currently unavailable."));
}

#[test]
fn strategy_assembly_standalone_senator_layout_matches_renderer() {
    assert_eq!(STRATEGY_ASSEMBLY_SENATOR_RENDER_OFFSET, 0x43_FDF0);
    assert_eq!(
        STRATEGY_ASSEMBLY_SENATOR_COUNT_OFFSET,
        STRATEGY_ASSEMBLY_SENATOR_CONTROL_OFFSET + 0x0C
    );
    assert_eq!(
        STRATEGY_ASSEMBLY_SENATOR_SELECTED_OFFSET,
        STRATEGY_ASSEMBLY_SENATOR_CONTROL_OFFSET + MENU_SELECTED_FIELD_OFFSET
    );
    assert_eq!(
        STRATEGY_ASSEMBLY_SENATOR_ROWS_OFFSET,
        STRATEGY_ASSEMBLY_SENATOR_CONTROL_OFFSET + 9 * 3 * size_of::<usize>()
    );
    assert!(STRATEGY_ASSEMBLY_SENATOR_UI_SNAPSHOT_SIZE > STRATEGY_ASSEMBLY_SENATOR_ROWS_OFFSET);
}

#[test]
fn strategy_assembly_senator_mapping_and_speech_follow_the_render_logic() {
    assert_eq!(strategy_assembly_senator_name_string_id(0), 0x2C76);
    assert_eq!(strategy_assembly_senator_name_string_id(1), 0x2CD3);
    assert_eq!(strategy_assembly_senator_name_string_id(0x2B), 0x2CFD);
    assert_eq!(strategy_assembly_senator_class_string_id(4), 0x2C7A);
    assert_eq!(strategy_assembly_senator_class_string_id(5), 0x2C79);
    assert_eq!(strategy_assembly_senator_class_string_id(10), 0x2C78);
    assert_eq!(strategy_assembly_senator_class_string_id(15), 0x2C77);
    assert_eq!(strategy_assembly_senator_preference_string_id(1), 0x2BE4);
    assert_eq!(strategy_assembly_senator_preference_string_id(2), 0x2BE6);
    assert_eq!(strategy_assembly_senator_preference_string_id(8), 0x2BF2);
    assert_eq!(strategy_assembly_senator_preference_string_id(9), 0x2BF2);
    assert_eq!(strategy_assembly_senator_preference_string_id(20), 0x2BFB);
    assert_eq!(strategy_assembly_senator_preference_string_id(33), 0x2BFB);
    assert_eq!(strategy_assembly_senator_preference_string_id(36), 0x2925);
    assert_eq!(strategy_assembly_senator_preference_string_id(0), 0x27AB);
    assert_eq!(
        format_strategy_assembly_senator_preference("Prefers: %s", "Swords"),
        "Prefers: Swords"
    );
    assert_eq!(
        format_strategy_assembly_senator_preference("Objet désiré : %s", "Épées"),
        "Objet désiré : Épées"
    );

    let snapshot = StrategyAssemblySenatorSpeechSnapshot {
        root: 0x10000,
        state: STRATEGY_ASSEMBLY_SENATOR_LIST_STATE,
        control: 0x20000,
        selected: 2,
        count: 10,
        roster_record: 0x30000,
        senator_id: 7,
        master_record: 0x40000,
        name_kind: 3,
        class_rank: 18,
        preference: 2,
        label: "Prinny Party".to_string(),
        class_label: "Super High-Class Senator".to_string(),
        preference_text: "Prefers: Swords".to_string(),
        description: "Sen. Example is a Super High-Class Senator".to_string(),
    };
    assert_eq!(
        format_strategy_assembly_senator_speech(&snapshot),
        "Prinny Party, senator 3 of 10. Prefers: Swords. Sen. Example is a Super High-Class Senator."
    );
    let context = format_strategy_assembly_senator_context_detail(&snapshot);
    assert!(context.contains("individual name"));
    assert!(context.contains("names, not current actions or behavior traits"));
    assert!(context.contains("broad level and strength tiers"));
    assert!(context.contains("They do not describe the senator's opinion"));
    assert!(context.contains("other senators in the same party"));

    let mut parent_help_during_exit = snapshot.clone();
    parent_help_during_exit.description.clear();
    assert!(strategy_assembly_senator_automatic_row_unchanged(
        &snapshot,
        &parent_help_during_exit
    ));

    let next_row = StrategyAssemblySenatorSpeechSnapshot {
        selected: snapshot.selected + 1,
        senator_id: snapshot.senator_id + 1,
        ..snapshot.clone()
    };
    assert!(!strategy_assembly_senator_automatic_row_unchanged(
        &snapshot, &next_row
    ));

    let without_class_in_help = StrategyAssemblySenatorSpeechSnapshot {
        description: "A reliable voter".to_string(),
        ..snapshot
    };
    assert_eq!(
        format_strategy_assembly_senator_speech(&without_class_in_help),
        "Prinny Party, senator 3 of 10. Prefers: Swords. Class: Super High-Class Senator. A reliable voter."
    );
}

fn squad_shop_test_snapshot(view: SquadShopViewKind) -> SquadShopSpeechSnapshot {
    SquadShopSpeechSnapshot {
        root: 0x10000,
        state: match view {
            SquadShopViewKind::SquadList => SQUAD_SHOP_LIST_STATE,
            SquadShopViewKind::Strengthen => SQUAD_SHOP_STRENGTHEN_STATE,
            _ => SQUAD_SHOP_MEMBER_STATE,
        },
        view,
        squad_position: 0,
        squad_count: 12,
        squad_id: 0,
        group_id: 1,
        master_record: 0x20000,
        name: "Capture Squad".to_string(),
        summary: "Enables the use of Capture.".to_string(),
        current_level: 2,
        max_level: 5,
        progress: 120,
        contributed_prisoners: 3,
        current_threshold: 100,
        next_threshold: Some(250),
        current_capacity: 4,
        max_capacity: 8,
        member_names: vec!["Killia".to_string(), "Seraphina".to_string()],
        selected_slot: None,
        selected: None,
        count: None,
        character: None,
        character_name: None,
        prisoner_contribution: None,
        prisoner_tripled: false,
        current_effect: "Capture chance increased.".to_string(),
        level_effects: vec![
            "Level 1: Enables Capture.".to_string(),
            "Level 2: Capture chance increased.".to_string(),
            "Level 3: More prisoners can be captured.".to_string(),
            "Level 5: Maximum Capture benefit.".to_string(),
        ],
        detail_page: 0,
    }
}

#[test]
fn squad_level_and_prisoner_strength_follow_native_arithmetic() {
    let thresholds = [100, 250, 500, 1_000];
    assert_eq!(squad_current_level_from_thresholds(0, 5, &thresholds), 1);
    assert_eq!(squad_current_level_from_thresholds(99, 5, &thresholds), 1);
    assert_eq!(squad_current_level_from_thresholds(100, 5, &thresholds), 2);
    assert_eq!(squad_current_level_from_thresholds(999, 5, &thresholds), 4);
    assert_eq!(
        squad_current_level_from_thresholds(1_000, 5, &thresholds),
        5
    );
    assert_eq!(squad_prisoner_contribution(10, 5, false), Some(15));
    assert_eq!(squad_prisoner_contribution(10, 5, true), Some(45));
    assert_eq!(squad_prisoner_contribution(-10, 5, false), None);
}

#[test]
fn squad_roster_speech_reports_level_capacity_summary_and_effect() {
    let snapshot = squad_shop_test_snapshot(SquadShopViewKind::SquadList);
    assert_eq!(
        format_squad_shop_speech(None, &snapshot),
        "Capture Squad, squad 1 of 12. Level 2 of 5. 2 of 4 member slots filled. Enables the use of Capture. Current effect: Capture chance increased."
    );
    let detail = format_squad_shop_context_detail(&snapshot);
    assert!(detail.contains("Squad strength 20 of 150 toward level 3."));
    assert!(detail.contains("Members: Killia, Seraphina."));
    assert!(detail.contains("Next level effect: More prisoners can be captured."));
}

#[test]
fn squad_member_effect_and_strengthening_views_are_distinct() {
    let member = SquadShopSpeechSnapshot {
        view: SquadShopViewKind::MemberSlot,
        selected_slot: Some(0),
        character: Some(0x30000),
        character_name: Some("Killia".to_string()),
        ..squad_shop_test_snapshot(SquadShopViewKind::MemberSlot)
    };
    assert_eq!(
        format_squad_shop_speech(None, &member),
        "Killia. Squad leader, slot 1 of 8 in Capture Squad. Character detail page 1 of 5."
    );

    let changed_page = SquadShopSpeechSnapshot {
        detail_page: 1,
        ..member.clone()
    };
    assert_eq!(
        format_squad_shop_speech(Some(&member), &changed_page),
        "Character detail page 2 of 5."
    );

    let effects = squad_shop_test_snapshot(SquadShopViewKind::LevelEffects);
    assert_eq!(
        format_squad_shop_speech(None, &effects),
        "Capture Squad squad effects. Current level 2 of 5. Current effect: Capture chance increased. Next level: More prisoners can be captured. Press F12 to read all level effects."
    );
    assert!(
        format_squad_shop_context_detail(&effects).contains("Level 5: Maximum Capture benefit.")
    );

    let strengthen = SquadShopSpeechSnapshot {
        selected: Some(2),
        count: Some(7),
        character: Some(0x40000),
        character_name: Some("Prisoner Prinny".to_string()),
        prisoner_contribution: Some(45),
        prisoner_tripled: true,
        ..squad_shop_test_snapshot(SquadShopViewKind::Strengthen)
    };
    assert_eq!(
        format_squad_shop_speech(None, &strengthen),
        "Prisoner Prinny, prisoner 3 of 7. Adds 45 squad strength to Capture Squad. Level 2 of 5. Squad strength 20 of 150 toward level 3."
    );
}

#[test]
fn cheat_shop_page_controls_count_as_menu_interactions() {
    assert!(is_menu_interaction_key("Q"));
    assert!(is_menu_interaction_key("E"));
    assert!(is_menu_interaction_key("GamepadLeftShoulder"));
    assert!(is_menu_interaction_key("GamepadRightShoulder"));
}

#[test]
fn strategy_assembly_character_control_uses_the_exact_layout_base_offset() {
    let root = 0x500000usize;
    let control = root + STRATEGY_ASSEMBLY_CHARACTER_CONTROL_OFFSET;
    assert_eq!(
        strategy_assembly_root_from_character_control(control),
        Some(root)
    );
    assert_eq!(
        strategy_assembly_root_from_character_control(
            STRATEGY_ASSEMBLY_CHARACTER_CONTROL_OFFSET - 1
        ),
        None
    );
}

#[test]
fn strategy_assembly_live_bill_bounds_reject_the_captured_inactive_senator_garbage() {
    assert!(strategy_assembly_list_position_is_valid(31, 0, 512));
    assert!(strategy_assembly_list_position_is_valid(31, 9, 512));
    assert!(!strategy_assembly_list_position_is_valid(
        1_234_205_932,
        -1_638_674_919,
        512
    ));
    assert!(!strategy_assembly_list_position_is_valid(31, 31, 512));
}

#[test]
fn strategy_assembly_fallback_requires_picker_confirmation_or_a_bill_change() {
    assert!(strategy_assembly_fallback_evidence(false, true, false));
    assert!(strategy_assembly_fallback_evidence(true, false, true));
    assert!(!strategy_assembly_fallback_evidence(false, false, true));
    assert!(!strategy_assembly_fallback_evidence(true, false, false));
}

#[test]
fn strategy_assembly_bill_navigation_does_not_require_a_sampled_confirmation() {
    let observed = strategy_assembly_fallback_observation(1_168, 0, 0, 1_435, 1_435, true);
    assert_eq!(
        observed,
        StrategyAssemblyFallbackObservation {
            fresh_character_confirmation: false,
            recent_navigation: true,
            acquire: true,
        }
    );
    assert!(!strategy_assembly_fallback_observation(1_168, 0, 0, 1_435, 1_435, false).acquire);
    assert!(!strategy_assembly_fallback_observation(1_500, 0, 0, 1_435, 1_500, true).acquire);
}

#[test]
fn strategy_assembly_picker_confirmation_accepts_delayed_enter_but_not_stale_controls() {
    assert!(strategy_assembly_picker_confirmation_is_live(
        2_341, 2_684, 2_341, 2_760, false
    ));
    assert!(!strategy_assembly_picker_confirmation_is_live(
        2_341, 2_684, 2_800, 2_820, false
    ));
    assert!(strategy_assembly_picker_confirmation_is_live(
        2_341, 2_825, 2_800, 2_900, false
    ));
    assert!(!strategy_assembly_picker_confirmation_is_live(
        2_341, 2_825, 2_800, 2_900, true
    ));
}

#[test]
fn strategy_assembly_query_recovery_requires_a_visible_matching_bill() {
    let candidate = StrategyAssemblyOwnerCandidate {
        root: 0x500000,
        vtable: 0x140000000,
        bill_count: 31,
        bill_selected: 5,
    };
    assert!(strategy_assembly_fallback_query_matches(
        true, 0x500000, 31, 5, &candidate
    ));
    assert!(!strategy_assembly_fallback_query_matches(
        false, 0x500000, 31, 5, &candidate
    ));
    assert!(!strategy_assembly_fallback_query_matches(
        true, 0x500000, 31, 4, &candidate
    ));
}

#[test]
fn room_actor_probe_keeps_only_event_shaped_fields_with_offsets() {
    let mut bytes = vec![0u8; 0x30];
    bytes[0x10..0x14].copy_from_slice(&STRATEGY_ASSEMBLY_EVENT_ID.to_le_bytes());
    bytes[0x1C..0x20].copy_from_slice(&9_999_999i32.to_le_bytes());
    bytes[0x20..0x24].copy_from_slice(&999_999i32.to_le_bytes());
    bytes[0x24..0x28].copy_from_slice(&10_000_000i32.to_le_bytes());
    assert_eq!(
        hub_actor_event_like_fields(&bytes),
        vec![(0x10, STRATEGY_ASSEMBLY_EVENT_ID), (0x1C, 9_999_999)]
    );
}

#[test]
fn strategy_assembly_room_senators_cycle_and_report_captured_grid_positions() {
    let make_actor = |slot, character_id, name: &str, tile_x, tile_y| StrategyAssemblyRoomActor {
        slot,
        address: 0x10000 + slot * HUB_ACTOR_STRIDE,
        character: 0x50000 + slot * 0x1000,
        character_id,
        name: name.to_string(),
        class_name: "Shooter".to_string(),
        viewpoint: Some(-12),
        viewpoint_label: "Strongly Against".to_string(),
        preference_text: "Prefers: Swords".to_string(),
        sleeping: false,
        drunk: false,
        speakers_active: false,
        tile_x,
        tile_y,
    };
    let actors = vec![
        make_actor(0, 1112, "Sen. Drill Shot", 14, 8),
        make_actor(1, 1180, "Sen. Researcher", 7, 2),
    ];
    assert!(is_strategy_assembly_room_senator_name("Sen. Drill Shot"));
    assert!(!is_strategy_assembly_room_senator_name("Strategy Assembly"));
    assert_eq!(battle_world_to_tile(174.0, 12.0), 14);
    assert_eq!(battle_world_to_tile(102.0, 12.0), 8);
    assert_eq!(
        cycled_strategy_assembly_room_actor_index(&actors, None, 1),
        Some(0)
    );
    assert_eq!(
        cycled_strategy_assembly_room_actor_index(&actors, None, -1),
        Some(1)
    );
    assert_eq!(
        cycled_strategy_assembly_room_actor_index(&actors, Some(&actors[1]), 1),
        Some(0)
    );
    assert_eq!(
        cycled_strategy_assembly_room_actor_index(&actors, Some(&actors[1]), 0),
        Some(1)
    );
    assert_eq!(
        format_strategy_assembly_room_actor_selection(&actors[0], 0, actors.len()),
        "Sen. Drill Shot, Shooter. Strongly Against, about 38 percent yes. Prefers: Swords. 1 of 2."
    );
    let affected = StrategyAssemblyRoomActor {
        sleeping: true,
        drunk: true,
        speakers_active: true,
        ..actors[0].clone()
    };
    let affected_message =
        format_strategy_assembly_room_actor_selection(&affected, 0, actors.len());
    assert!(affected_message.contains("sleeping; this senator will not vote"));
    assert!(affected_message.contains("drunk; ordinary bribe reactions"));
    assert!(affected_message.contains("Speakers active; voting power is doubled"));
    assert_eq!(
        format_strategy_assembly_room_movement_keys((8, 16), (14, 8)),
        "Hold S. 8 grids away. Guidance updates automatically."
    );
    assert_eq!(
        format_strategy_assembly_room_movement_keys((0, 0), (-1, 1)),
        "Hold W. 1 grid away. Guidance updates automatically."
    );
    assert_eq!(
        format_strategy_assembly_room_movement_keys((0, 0), (-1, -1)),
        "Hold A. 1 grid away. Guidance updates automatically."
    );
    assert_eq!(
        format_strategy_assembly_room_movement_keys((0, 0), (1, -1)),
        "Hold S. 1 grid away. Guidance updates automatically."
    );
    assert_eq!(
        format_strategy_assembly_room_movement_keys((0, 0), (1, 1)),
        "Hold D. 1 grid away. Guidance updates automatically."
    );
    assert_eq!(
        format_strategy_assembly_room_movement_keys((0, 0), (1, 0)),
        "Hold S and D together. 1 grid away. Guidance updates automatically."
    );
    assert_eq!(
        format_strategy_assembly_room_movement_keys((14, 8), (14, 8)),
        "Stop. You share this senator's grid coordinate."
    );
    assert_eq!(
        format_strategy_assembly_room_navigation_command(
            "Sen. Drill Shot",
            StrategyAssemblyRoomMovementCommand::S,
            8,
            true,
            true,
        ),
        "Route to Sen. Drill Shot. Hold S. 8 grids remaining."
    );
    assert_eq!(
        format_strategy_assembly_room_navigation_command(
            "Sen. Drill Shot",
            StrategyAssemblyRoomMovementCommand::A,
            3,
            false,
            true,
        ),
        "Hold A. 3 grids remaining."
    );
    assert!(strategy_assembly_room_key_is_down(
        StrategyAssemblyRoomMovementKey::S,
        input_mask("S")
    ));
    assert!(strategy_assembly_room_key_is_down(
        StrategyAssemblyRoomMovementKey::S,
        input_mask("Down")
    ));
    assert!(!strategy_assembly_room_key_is_down(
        StrategyAssemblyRoomMovementKey::S,
        input_mask("W")
    ));
    assert!(strategy_assembly_room_command_is_down(
        StrategyAssemblyRoomMovementCommand::SAndD,
        input_mask("S") | input_mask("D")
    ));
    assert!(!strategy_assembly_room_command_is_down(
        StrategyAssemblyRoomMovementCommand::SAndD,
        input_mask("S")
    ));
    assert!(strategy_assembly_room_command_is_exactly_down(
        StrategyAssemblyRoomMovementCommand::SAndD,
        input_mask("S") | input_mask("D")
    ));
    assert!(!strategy_assembly_room_command_is_exactly_down(
        StrategyAssemblyRoomMovementCommand::SAndD,
        input_mask("S")
    ));
    assert!(!strategy_assembly_room_command_is_exactly_down(
        StrategyAssemblyRoomMovementCommand::SAndD,
        input_mask("S") | input_mask("D") | input_mask("W")
    ));
    assert!(strategy_assembly_room_any_movement_key_is_down(input_mask(
        "Left"
    )));
    assert_eq!(
        strategy_assembly_room_waypoint_distance_squared((30.0, 114.0), (2, 9), 12.0),
        0.0
    );
}

#[test]
fn strategy_assembly_room_direct_activation_requires_a_unique_non_player_roster_target() {
    let slots = [7, 19, 41];
    assert_eq!(
        strategy_assembly_room_roster_target_index(&slots, 1, 41),
        Ok(2)
    );
    assert_eq!(
        strategy_assembly_room_roster_target_index(&slots, 1, 19),
        Err("target_is_player")
    );
    assert_eq!(
        strategy_assembly_room_roster_target_index(&slots, 3, 41),
        Err("player_index_out_of_range")
    );
    assert_eq!(
        strategy_assembly_room_roster_target_index(&[7, 41, 41], 0, 41),
        Err("target_duplicated_in_roster")
    );
    assert_eq!(
        strategy_assembly_room_roster_target_index(&slots, -1, 99),
        Err("target_missing_from_roster")
    );
    assert_eq!(
        strategy_assembly_room_roster_target_index(&slots, -1, usize::MAX),
        Err("target_slot_out_of_range")
    );
}

#[test]
fn strategy_assembly_room_route_uses_the_native_collision_mask() {
    let mut cells = vec![0u8; BATTLE_GRID_SIDE * BATTLE_GRID_SIDE];
    for y in 0..4 {
        cells[2 * BATTLE_GRID_SIDE + y] = 1;
    }
    let map = StrategyAssemblyRoomCollisionMap {
        width: 6,
        height: 5,
        cells,
    };
    let route =
        strategy_assembly_room_route(&map, (1, 1), (4, 1), &HashSet::new(), &HashSet::new())
            .expect("route around wall");
    assert_eq!(route.first(), Some(&(1, 1)));
    assert_eq!(route.last(), Some(&(4, 1)));
    assert!(route.contains(&(2, 4)));
    assert!(route.iter().all(|tile| map.is_walkable(*tile)));
    let (command, next_tile, distance) =
        strategy_assembly_room_route_instruction(&route).expect("first instruction");
    assert_eq!(command, StrategyAssemblyRoomMovementCommand::WAndD);
    assert_eq!(next_tile, (1, 2));
    assert_eq!(distance, (route.len() - 1) as i32);

    let occupied = HashSet::from([(1, 2)]);
    let open_map = StrategyAssemblyRoomCollisionMap {
        width: 5,
        height: 5,
        cells: vec![0u8; BATTLE_GRID_SIDE * BATTLE_GRID_SIDE],
    };
    let around_senator =
        strategy_assembly_room_route(&open_map, (0, 2), (4, 2), &occupied, &HashSet::new())
            .expect("route around occupied senator");
    assert!(!around_senator[1..around_senator.len() - 1].contains(&(1, 2)));
}

#[test]
fn strategy_assembly_room_viewpoint_matches_the_games_display_and_vote_bands() {
    let boundaries = [
        (-120, 0, 0x2C81),
        (-40, 0, 0x2C81),
        (-39, 1, 0x2C82),
        (-26, 1, 0x2C82),
        (-25, 2, 0x2C83),
        (-16, 2, 0x2C83),
        (-15, 3, 0x2C84),
        (-11, 3, 0x2C84),
        (-10, 4, 0x2C85),
        (-5, 4, 0x2C85),
        (-4, 5, 0x2C86),
        (4, 5, 0x2C86),
        (5, 6, 0x2C87),
        (10, 6, 0x2C87),
        (11, 7, 0x2C88),
        (15, 7, 0x2C88),
        (16, 8, 0x2C89),
        (25, 8, 0x2C89),
        (26, 9, 0x2C8A),
        (39, 9, 0x2C8A),
        (40, 10, 0x2C8B),
        (120, 10, 0x2C8B),
    ];
    for (viewpoint, band, string_id) in boundaries {
        assert_eq!(strategy_assembly_room_viewpoint_band(viewpoint), band);
        assert_eq!(
            strategy_assembly_room_viewpoint_string_id(viewpoint),
            string_id
        );
    }
    assert_eq!(strategy_assembly_room_base_yes_chance(-120), 2);
    assert_eq!(strategy_assembly_room_base_yes_chance(0), 50);
    assert_eq!(strategy_assembly_room_base_yes_chance(120), 97);
}

#[test]
fn strategy_assembly_bribe_reactions_match_the_native_interest_calculation() {
    assert_eq!(strategy_assembly_bribe_item_category(9), 8);
    assert_eq!(strategy_assembly_bribe_item_category(22), 0x14);
    assert_eq!(strategy_assembly_bribe_item_category(27), 0x14);
    assert_eq!(strategy_assembly_bribe_item_category(8), 8);
    assert_eq!(strategy_assembly_bribe_preference_category(9), 8);

    assert_eq!(strategy_assembly_bribe_base_delta(24, true), 3);
    assert_eq!(strategy_assembly_bribe_base_delta(25, true), 5);
    assert_eq!(strategy_assembly_bribe_base_delta(50, true), 10);
    assert_eq!(strategy_assembly_bribe_base_delta(100, true), 20);
    assert_eq!(strategy_assembly_bribe_base_delta(24, false), -3);
    assert_eq!(strategy_assembly_bribe_base_delta(25, false), 3);
    assert_eq!(strategy_assembly_bribe_base_delta(50, false), 5);
    assert_eq!(strategy_assembly_bribe_base_delta(100, false), 10);

    for (delta, expected) in [(-4, 0), (-3, 1), (2, 1), (3, 2), (5, 3), (10, 4)] {
        assert_eq!(
            strategy_assembly_bribe_reaction_index(1, Some(delta), false),
            Some(expected)
        );
    }
    assert_eq!(
        strategy_assembly_bribe_reaction_index(0x824, None, false),
        Some(7)
    );
    assert_eq!(
        strategy_assembly_bribe_reaction_index(0x821, None, false),
        Some(8)
    );
    assert_eq!(
        strategy_assembly_bribe_reaction_index(0x823, None, false),
        Some(9)
    );
    assert_eq!(
        strategy_assembly_bribe_reaction_index(0x822, Some(5), true),
        Some(10)
    );
    assert_eq!(
        strategy_assembly_bribe_reaction_index(0x822, Some(5), false),
        Some(3)
    );
    assert_eq!(
        strategy_assembly_bribe_reaction_index(0x81A, None, false),
        Some(11)
    );
    assert_eq!(
        strategy_assembly_bribe_reaction_index(0x825, None, false),
        Some(12)
    );
    assert_eq!(strategy_assembly_bribe_reaction_index(1, None, false), None);
    assert_eq!(STRATEGY_ASSEMBLY_BRIBE_REACTION_STRING_IDS[0], 0x2CAE);
    assert_eq!(STRATEGY_ASSEMBLY_BRIBE_REACTION_STRING_IDS[12], 0x2CD2);
    assert_eq!(
        format_strategy_assembly_bribe_delta(-3),
        " Opinion minus 3."
    );
    assert_eq!(
        format_strategy_assembly_bribe_delta(10),
        " Opinion plus 10."
    );
    assert_eq!(
        format_strategy_assembly_drunk_bribe_deltas(15, -10),
        " Drunkenness gives equal chances of viewpoint change plus 15 or minus 10."
    );
    assert_eq!(
        strategy_assembly_room_apply_positive_bribe_progress(10, 0, 0, 100.0),
        Some(10)
    );
    assert_eq!(
        strategy_assembly_room_apply_positive_bribe_progress(10, 1, 3, 100.0),
        Some(15)
    );
    assert_eq!(
        strategy_assembly_room_apply_positive_bribe_progress(-10, 1, 3, 100.0),
        Some(-10)
    );
    assert!(strategy_assembly_bribe_item_effect(0x821, false)
        .unwrap()
        .contains("only item a sleeping senator accepts"));
    assert!(strategy_assembly_bribe_item_effect(0x823, false)
        .unwrap()
        .contains("50 percent chance"));
    assert!(strategy_assembly_bribe_item_effect(0x824, false)
        .unwrap()
        .contains("Sleeping senators do not vote"));
    assert_eq!(
        strategy_assembly_bribe_item_effect(0x825, false),
        Some("Effect: doubles this senator's voting power.")
    );
    assert!(strategy_assembly_bribe_item_effect(0x822, true)
        .unwrap()
        .contains("clears drunkenness"));
    assert!(strategy_assembly_bribe_item_effect(0x822, false)
        .unwrap()
        .contains("acts as an ordinary bribe"));
}

#[test]
fn strategy_assembly_room_manual_actions_and_payment_are_fully_spoken() {
    assert_eq!(
        strategy_assembly_room_menu_string_id(STRATEGY_ASSEMBLY_ROOM_VOTE_MENU_STATE, false, 0),
        Some(0x2CB9)
    );
    assert_eq!(
        strategy_assembly_room_menu_string_id(
            STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE,
            false,
            1
        ),
        Some(0x2CBF)
    );
    assert_eq!(
        strategy_assembly_room_menu_string_id(STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE, true, 1),
        Some(0x2CC0)
    );
    assert_eq!(
        strategy_assembly_room_menu_count(STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE, false),
        Some(3)
    );
    assert_eq!(
        strategy_assembly_room_menu_count(STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE, true),
        Some(2)
    );

    let pay_up = StrategyAssemblyRoomActionSpeechSnapshot::Menu {
        root: 0x10000,
        state: STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE,
        selected: 1,
        count: 3,
        string_id: 0x2CBF,
        label: "Pay Up".to_string(),
    };
    assert_eq!(
        format_strategy_assembly_room_action_speech(None, &pay_up),
        "Pay Up, 2 of 3. Open an HL offer screen. The displayed approval rate changes with the amount offered."
    );

    let payment = StrategyAssemblyRoomActionSpeechSnapshot::Payment {
        root: 0x10000,
        state: STRATEGY_ASSEMBLY_ROOM_PAYMENT_STATE,
        amount: 1_000,
        current_hl: 25_000,
        selected_digit: 3,
        approval_rate: Some(68),
        label: "Pay Asked Amount".to_string(),
        approval_label: "Approval Rate: %3d％".to_string(),
    };
    assert_eq!(
        format_strategy_assembly_room_action_speech(None, &payment),
        "Pay Asked Amount. Offer 1000 HL. Approval Rate: 68 percent. Current HL: 25000. Selected thousands place, digit 4 of 13."
    );
    let changed_amount = StrategyAssemblyRoomActionSpeechSnapshot::Payment {
        root: 0x10000,
        state: STRATEGY_ASSEMBLY_ROOM_PAYMENT_STATE,
        amount: 2_000,
        current_hl: 25_000,
        selected_digit: 3,
        approval_rate: Some(74),
        label: "Pay Asked Amount".to_string(),
        approval_label: "Approval Rate: %3d％".to_string(),
    };
    assert_eq!(
        format_strategy_assembly_room_action_speech(Some(&payment), &changed_amount),
        "2000 HL. Approval Rate: 74 percent."
    );
    let changed_digit = StrategyAssemblyRoomActionSpeechSnapshot::Payment {
        root: 0x10000,
        state: STRATEGY_ASSEMBLY_ROOM_PAYMENT_STATE,
        amount: 2_000,
        current_hl: 25_000,
        selected_digit: 2,
        approval_rate: Some(74),
        label: "Pay Asked Amount".to_string(),
        approval_label: "Approval Rate: %3d％".to_string(),
    };
    assert_eq!(
        format_strategy_assembly_room_action_speech(Some(&changed_amount), &changed_digit),
        "Selected hundreds place. 2000 HL. Approval Rate: 74 percent."
    );
    assert_eq!(
        strategy_assembly_room_payment_digit_label(12),
        Some("trillions place")
    );
    assert_eq!(strategy_assembly_room_payment_digit_label(13), None);
    assert_eq!(strategy_assembly_room_payment_divisor(0, 99), 100);
    assert_eq!(strategy_assembly_room_payment_divisor(1, 6), 100);
    assert_eq!(strategy_assembly_room_payment_divisor(1, 7), 50);
}

#[test]
fn hub_chests_are_recognised_and_cycled_one_by_one() {
    assert!(is_treasure_chest(0, 5000));
    assert!(!is_treasure_chest(0, 9000));
    assert!(!is_treasure_chest(3_200_000, 5000));
    let chest = |slot| HubInteractableActor {
        slot,
        address: slot * 0x1000,
        event_id: 0,
        character_id: 5000,
        destination_index: usize::MAX,
        name: None,
    };
    let chests = [chest(40), chest(41), chest(42)];
    assert_eq!(
        cycled_hub_interactable_index(&chests, Some(&chests[1]), 1),
        Some(2)
    );
    assert_eq!(
        cycled_hub_interactable_index(&chests, Some(&chests[1]), -1),
        Some(0)
    );
}

#[test]
fn hub_passers_by_and_objects_are_cycled_one_by_one() {
    let other = |slot, event_id, character_id| HubInteractableActor {
        slot,
        address: slot * 0x1000,
        event_id,
        character_id,
        destination_index: usize::MAX,
        name: Some("Someone".to_string()),
    };
    // Two of the same class, then two objects.
    let list = [
        other(20, PASSER_BY_EVENT_ID, 2010),
        other(21, PASSER_BY_EVENT_ID, 2010),
        other(50, 7_000_000, 9000),
        other(51, 7_000_500, 9000),
    ];
    for index in 0..list.len() {
        assert_eq!(
            cycled_hub_interactable_index(&list, Some(&list[index]), 1),
            Some((index + 1) % list.len())
        );
    }
    assert!(!list[0].is_object());
    assert!(list[2].is_object() && list[3].is_object());
    assert_eq!(hub_object_name(7_000_101), None);
    assert_eq!(hub_object_name(2_002_000), None);
}

#[test]
fn hub_objects_match_the_games_own_table() {
    let table = game_text::database_file("TownEtcCenter.dat");
    let events = table[4..]
        .chunks_exact(0x34)
        .map(|row| i32::from_le_bytes(row[0x10..0x14].try_into().unwrap()))
        .collect::<Vec<_>>();
    assert_eq!(events.len(), 13);
    assert!(events.iter().all(|event| hub_object_name(*event).is_some()));
}

#[test]
fn shop_prompt_reads_amount_total_and_missing_funds() {
    let buy = |amount, total| ShopPrompt::Buy {
        item: 0x10000,
        amount,
        total,
        funds: Some(1065),
    };
    assert_eq!(
        format_shop_prompt(None, &buy(1, 470)),
        "How many? 1, 470 HL. You have 1065 HL."
    );
    assert_eq!(
        format_shop_prompt(Some(&buy(1, 470)), &buy(2, 940)),
        "2, 940 HL."
    );
    assert_eq!(
        format_shop_prompt(Some(&buy(2, 940)), &buy(3, 1410)),
        "3, 1410 HL, not enough HL."
    );
    let sell = ShopPrompt::SellMarked {
        count: 2,
        total: 88,
    };
    assert_eq!(format_shop_prompt(None, &sell), "Sell 2 items for 88 HL?");
}

#[test]
fn function_key_press_survives_another_program_using_up_the_tap_bit() {
    assert!(function_key_edge(false, 0x8001));
    assert!(function_key_edge(false, 0x8000));
    assert!(function_key_edge(false, 0x0001));
    assert!(!function_key_edge(true, 0x8001));
    assert!(!function_key_edge(false, 0));
}

#[test]
fn strategy_assembly_room_states_match_the_menus_they_show() {
    assert_eq!(STRATEGY_ASSEMBLY_ROOM_REJECTION_MENU_STATE, 9);
    assert_eq!(STRATEGY_ASSEMBLY_ROOM_PAYMENT_STATE, 12);
    assert_eq!(
        STRATEGY_ASSEMBLY_BILL_CONTROL_OFFSET - STRATEGY_ASSEMBLY_LAYOUT_SHIFT,
        0xBD98
    );
    assert_eq!(
        STRATEGY_ASSEMBLY_CHARACTER_CONTROL_OFFSET - STRATEGY_ASSEMBLY_LAYOUT_SHIFT,
        0xA0
    );
    assert_eq!(
        strategy_assembly_approval_text("Approval Rate: %3d％", 7),
        "Approval Rate: 7 percent"
    );
    assert_eq!(
        strategy_assembly_approval_text("Proba de vote : %3d ％", 7),
        "Proba de vote : 7 percent"
    );
}

#[test]
fn assembly_screens_describe_rows_the_room_and_the_vote() {
    assert_eq!(
        format_assembly_row(Some("Which one?"), "Must Have!", 0, 3, "Current sub class"),
        "Which one? Must Have!, 1 of 3. Current sub class."
    );
    let mut message = String::new();
    push_sentence(&mut message, "Must Have!");
    push_sentence(&mut message, "");
    push_sentence(&mut message, "Opinion plus 10");
    assert_eq!(message, "Must Have! Opinion plus 10.");
    assert_eq!(
        format_assembly_room_greeting(Some("Good Stuff"), &[-50, -5, 0, 4, 5]),
        "Assembly room. Bill: Good Stuff. 5 senators: 1 leaning yes, 2 leaning no, 2 undecided. F11 goes through the senators, F12 opens the gift list for the chosen one, I opens the vote menu."
    );
    assert_eq!(
        format_assembly_vote_result(
            AssemblyVoteResult {
                passed: false,
                yes_power: 120,
                yes_count: 1,
                no_power: 900,
                no_count: 12,
            },
            "Good Stuff has been denied..."
        ),
        "Good Stuff has been denied... Yes: 120 votes from 1 senator. No: 900 votes from 12 senators."
    );
    assert_eq!(
        format_assembly_gift_result("Sen. Drill Shot", 12, "In Favor Of"),
        "Sen. Drill Shot is now In Favor Of, about 62 percent yes."
    );
}

#[test]
fn strategy_assembly_late_help_text_does_not_repeat_the_bill() {
    let row = StrategyAssemblySpeechSnapshot {
        root: 0x10000,
        state: STRATEGY_ASSEMBLY_BILL_LIST_STATE,
        control: 0x20000,
        selected: 0,
        count: 12,
        record: 0x30000,
        record_id: 42,
        status_code: 0,
        label: "Stronger Enemies".to_string(),
        description: String::new(),
        cost: 50,
        current_mana: Some(400),
    };
    let described = StrategyAssemblySpeechSnapshot {
        description: "Raises enemy strength".to_string(),
        ..row.clone()
    };
    assert_eq!(
        format_strategy_assembly_speech(Some(&row), &described),
        "Raises enemy strength."
    );
    let missing = StrategyAssemblySpeechSnapshot {
        status_code: 0x0C,
        ..row
    };
    assert!(format_strategy_assembly_speech(None, &missing)
        .contains("You don't have the required items."));
}

#[test]
fn evility_descriptions_include_their_numbers() {
    assert_eq!(
        fill_evility_description("ATK +%d％ for %d turns", [10, 3]).as_deref(),
        Some("ATK +10% for 3 turns")
    );
    assert_eq!(
        fill_evility_description("Prevents poison", [0, 0]).as_deref(),
        Some("Prevents poison")
    );
    assert_eq!(fill_evility_description("%d %d %d", [1, 2]), None);
    assert_eq!(fill_evility_description("Uses %s", [1, 2]), None);
}

#[test]
fn innocent_shop_reads_every_innocent_while_browsing_items() {
    let innocent = |name: &str, value, subdued| ItemInnocentDetail {
        name: name.to_string(),
        value,
        subdued,
    };
    let browsing = InnocentShopSpeechSnapshot {
        root: 0x10000,
        manager: 0x20000,
        control: 0x20030,
        item_selected: 4,
        item_count: 47,
        physical_index: 4,
        item_record: 0x30000,
        item_master: 0x40000,
        item_label: "Wave Spear".to_string(),
        browsing: true,
        innocents: Some(vec![
            innocent("Sentry", 1, false),
            innocent("Gladiator", 12, true),
        ]),
        selection_stage: 0,
        slot_selected: -1,
        slot_count: 4,
        innocent_id: 0,
        innocent_name: None,
        innocent_value: None,
        subdued: None,
        innocent_description: None,
    };
    assert_eq!(
        format_innocent_shop_speech(None, &browsing),
        "Wave Spear. 2 of 4 Innocent slots filled: Sentry 1, not subdued; Gladiator 12, subdued. 5 of 47."
    );
    let slots = InnocentShopSpeechSnapshot {
        browsing: false,
        slot_selected: 2,
        ..browsing.clone()
    };
    assert!(innocent_shop_speech_changed(&browsing, &slots));
    assert_eq!(
        format_innocent_shop_speech(Some(&browsing), &slots),
        "Choose an Innocent slot. Empty Innocent slot 3 of 4."
    );
    assert_eq!(format_item_innocents(0, None), "No Innocent slots.");
    assert_eq!(
        format_item_innocents(1, Some(&[])),
        "1 Innocent slot, all empty."
    );
    assert_eq!(format_item_innocents(4, None), "4 Innocent slots.");
}

#[test]
fn innocent_warehouse_reads_rows_and_moves() {
    let row = InnocentWarehouseRow {
        moving: false,
        source: None,
        selected: 2,
        count: 256,
        label: "Dietician 40, subdued".to_string(),
        description: Some("Add bonus points to an item's HP.".to_string()),
    };
    assert_eq!(
        format_warehouse_row(None, &row),
        "Innocent Warehouse. Dietician 40, subdued. Add bonus points to an item's HP. 3 of 256."
    );
    let moving = InnocentWarehouseRow {
        moving: true,
        source: Some("Sentry 1, subdued".to_string()),
        label: "Empty slot".to_string(),
        description: None,
        ..row.clone()
    };
    assert_eq!(
        format_warehouse_row(Some(&row), &moving),
        "Moving Sentry 1, subdued. Choose where it goes and confirm, or cancel to stop. Empty slot. 3 of 256."
    );
    assert!(format_warehouse_row(Some(&moving), &row).starts_with("Move selection ended."));
}

#[test]
fn skill_shop_view_reports_only_real_changes() {
    let view = SkillShopView {
        state: SKILL_SHOP_LEARN_EVILITY_STATE,
        character: 0x20000,
        category: 0,
        sorted_by_cost: false,
        page: 0,
        empty: false,
    };
    let none = SkillShopViewChange::default();
    assert_eq!(skill_shop_view_change(None, &view, false), none);
    assert_eq!(skill_shop_view_change(Some(&view), &view, false), none);

    let empty = SkillShopView {
        category: 17,
        empty: true,
        ..view.clone()
    };
    let change = skill_shop_view_change(Some(&view), &empty, false);
    assert!(change.category && !change.empty && !change.page);
    assert!(skill_shop_view_change(Some(&empty), &empty, false).empty);
    assert_eq!(skill_shop_view_change(Some(&empty), &empty, true), none);

    let page = SkillShopView {
        state: 4,
        page: 1,
        category: 5,
        ..view.clone()
    };
    assert_eq!(skill_shop_view_change(Some(&view), &page, false), none);
    let turned = SkillShopView {
        page: 2,
        ..page.clone()
    };
    assert!(skill_shop_view_change(Some(&page), &turned, false).page);

    assert_eq!(skill_shop_category_string_id(16), Some(0x312B));
    assert_eq!(skill_shop_category_string_id(17), Some(0x312F));
    assert_eq!(skill_shop_category_string_id(18), Some(0x312C));
    assert_eq!(skill_shop_category_string_id(19), None);
}

#[test]
fn character_evilities_separate_equipped_from_owned() {
    let names = |names: &[&str]| {
        names
            .iter()
            .map(|name| name.to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        format_character_evilities(
            &names(&["Cool Head"]),
            &names(&["Fatal Hit", "Violence"]),
            &names(&["Muscle Increase"])
        ),
        "Unique Evilities: Cool Head. Equipped common Evilities: Fatal Hit; Violence. Also owns 1, not equipped: Muscle Increase."
    );
    assert_eq!(
        format_character_evilities(&[], &[], &[]),
        "Unique Evilities: none. Equipped common Evilities: none. No other Evilities owned."
    );
}

#[test]
fn equipped_evilities_come_from_the_character_record() {
    let mut record = vec![0u8; 0x3000];
    let mut put = |offset: usize, value: i16| {
        record[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    };
    put(0x2EFA, 2);
    put(0x2EEE, 7);
    put(0x2EF0, -1);
    put(0x2F2C, 1);
    put(0x2EFC, 13);
    put(0x2F2E, 2);
    put(0x2F10, 13);
    put(0x2F12, 21);
    assert_eq!(
        unsafe { equipped_evilities(record.as_ptr() as usize) },
        Some((vec![7], vec![13, 21]))
    );
}

#[test]
fn scene_lines_name_the_highlighted_portrait() {
    let show = |slot, portrait| SkitCommand {
        kind: 0,
        slot,
        portrait,
        speaker: 0,
    };
    let highlight = |speaker| SkitCommand {
        kind: 0x0B,
        speaker,
        ..SkitCommand::default()
    };
    let text = SkitCommand {
        kind: 1,
        ..SkitCommand::default()
    };
    let wait = SkitCommand {
        kind: 0x0E,
        ..SkitCommand::default()
    };
    let script = [
        show(21, -100),
        show(22, 200),
        highlight(22),
        text,
        text,
        wait,
        show(21, 130),
        highlight(21),
        text,
        wait,
        highlight(-1),
        text,
        wait,
        show(3, 1200),
        SkitCommand {
            kind: 0x10,
            ..show(51, 0)
        },
        highlight(21),
        highlight(93),
        text,
        wait,
    ];
    let at = |end| skit_speakers(end, |index| script.get(index).copied());
    assert!(at(3).is_empty());
    assert_eq!(at(6), vec![2]);
    assert_eq!(at(8), vec![2]);
    assert_eq!(at(10), vec![1]);
    assert!(at(13).is_empty());
    assert_eq!(at(19), vec![1, 12]);
    assert_eq!(skit_cast_character(2), Some(40));
    assert_eq!(skit_cast_character(13), None);
    assert_eq!(
        format_spoken_line(Some("Seraphina"), "One third..."),
        "Seraphina: One third..."
    );
    assert_eq!(format_spoken_line(None, "One third..."), "One third...");
}

#[test]
fn a_hub_activation_fails_only_when_the_player_keeps_walking() {
    assert_eq!(hub_activation_failed(0, true), None);
    assert_eq!(hub_activation_failed(5, false), Some(false));
    assert_eq!(hub_activation_failed(89, true), None);
    assert_eq!(hub_activation_failed(90, true), Some(true));
}

#[test]
fn an_empty_equipment_list_warns_that_confirm_takes_the_item_off() {
    let mut snapshot = EquipmentSpeechSnapshot {
        root: 0,
        slot: 3,
        item_id: 1202,
        label: "Pot Lid".to_string(),
    };
    assert_eq!(
        empty_equipment_list_message("Armor 2", &snapshot),
        "Armor 2. You have nothing else to equip here. Confirm takes off Pot Lid."
    );
    snapshot.item_id = 0;
    assert_eq!(
        empty_equipment_list_message("Armor 2", &snapshot),
        "Armor 2. You have nothing to equip here."
    );
}

#[test]
fn equipment_comparison_reads_only_what_changes() {
    let current = CharacterStatusDetail {
        name: "Seraphina".to_string(),
        class_name: None,
        level: 4,
        current_hp: 55,
        current_sp: 12,
        stats: [93, 29, 53, 20, 23, 35, 36, 49],
        movement: [5, 20, 1, 5, 3, 16],
        elemental_resistances: [-25, 50, 0, 0],
        weapon_resistances: [0; 8],
        weapon_masteries: Vec::new(),
        aptitudes: [100; 8],
        equipment: Vec::new(),
    };
    let mut preview = current.clone();
    assert_eq!(equipment_stat_changes(&current, &preview), None);
    preview.current_hp = 40;
    preview.stats[3] = 24;
    preview.stats[7] = 47;
    preview.movement[0] = 6;
    preview.movement[5] = 21;
    preview.elemental_resistances[0] = 5;
    preview.weapon_resistances[7] = -10;
    assert_eq!(
        equipment_stat_changes(&current, &preview).as_deref(),
        Some(
            "DEF 20 to 24, SPD 49 to 47, move 5 to 6, critical 16 to 21 percent, \
             fire resistance minus 25 to 5 percent, monster resistance 0 to minus 10 percent"
        )
    );
}

#[test]
fn every_opened_equipment_list_is_read_even_with_the_same_item() {
    let focus = |slot, selected| {
        Some(EquipmentListFocus {
            root: 1,
            slot,
            worn_id: 5,
            item: Some((9, selected, 2)),
            sort: Some((0, 1)),
        })
    };
    let mut watch = EquipmentListWatch::default();
    let mut spoken =
        |focus: Option<EquipmentListFocus>| (0..5).filter(|_| watch.observe(focus.clone())).count();
    assert_eq!(spoken(None), 0);
    assert_eq!(spoken(focus(3, 0)), 1);
    assert_eq!(spoken(focus(3, 0)), 0);
    assert_eq!(spoken(focus(3, 1)), 1);
    assert_eq!(spoken(None), 0);
    assert_eq!(spoken(focus(3, 1)), 1);
    assert_eq!(spoken(focus(4, 1)), 1);
}

#[test]
fn a_new_equipment_order_is_named_once() {
    let mut watch = EquipmentListWatch::default();
    let mut order = |sort| {
        watch.observe(Some(EquipmentListFocus {
            root: 1,
            slot: 0,
            worn_id: 5,
            item: Some((9, 0, 2)),
            sort: Some(sort),
        }));
        watch.take_new_order()
    };
    assert_eq!(order((0, 1)), None);
    assert_eq!(order((2, 1)).as_deref(), Some("Sorted by level."));
    assert_eq!(order((2, 1)), None);
    assert_eq!(
        order((2, -1)).as_deref(),
        Some("Sorted by level, reversed.")
    );
}

#[test]
fn out_of_range_says_why() {
    let beyond = |detail: &str| Some(OutOfRangeReason::Beyond(detail.to_string()));
    let from = (5, 5);
    assert_eq!(
        out_of_range_reason(3, false, from, from),
        Some(OutOfRangeReason::OwnTile)
    );
    assert_eq!(
        out_of_range_reason(3, false, from, (7, 7)),
        beyond("1 tile too far")
    );
    assert_eq!(
        out_of_range_reason(3, true, from, (6, 6)),
        beyond("straight lines only")
    );
    assert_eq!(
        out_of_range_reason(3, true, from, (9, 7)),
        beyond("3 tiles too far, straight lines only")
    );
    // Within reach, so the reason lies elsewhere.
    assert_eq!(out_of_range_reason(3, false, from, (6, 6)), None);
    assert_eq!(format_skill_reach(4, true), "Range 4, straight lines only");
}

#[test]
fn geo_effects_give_their_own_reason_for_closing_a_tile() {
    // 1 is Lonely, 5 is No Entry and 6 is Absolute Area.
    assert_eq!(geo_entry_refusal_text_id(1), Some(0x2F1C));
    assert_eq!(geo_entry_refusal_text_id(5), Some(0x2F20));
    assert_eq!(geo_entry_refusal_text_id(6), Some(0x2F21));
    assert_eq!(geo_entry_refusal_text_id(0), None);
    assert_eq!(geo_entry_refusal_text_id(7), None);
}

#[test]
fn geo_effects_say_which_way_they_go() {
    assert_eq!(geo_effect_direction(5), Some("up"));
    assert_eq!(geo_effect_direction(46), Some("down"));
    assert_eq!(geo_effect_direction(12), None);
    assert_eq!(
        complete_geo_effect_help("ATK power increases for units on", Some("Panel")),
        "ATK power increases for units on Panel."
    );
    assert_eq!(
        complete_geo_effect_help("Panels expand outward away from the Panel.", Some("Panel")),
        "Panels expand outward away from the Panel."
    );
}

#[test]
fn interrogation_methods_and_results_are_described() {
    let kevin = |sp| PrisonerSummary {
        name: "Kevin".to_string(),
        sp,
        max_sp: 40,
    };
    assert_eq!(prisoner_sp_note(&kevin(34)), "SP 34 of 40");
    assert_eq!(prisoner_sp_note(&kevin(0)), "Already interrogated");
    assert_eq!(method_stat(3), Some(("DEF", 3)));
    assert_eq!(method_stat(2), None);
    assert_eq!(
        method_note(
            Some("Whip"),
            Some(("DEF", Some(("Kevin", 20)))),
            Some("Call me Madam Seraphina!")
        ),
        "Whip. Against DEF, Kevin has 20. Call me Madam Seraphina!"
    );
    assert_eq!(method_note(None, Some(("HP", None)), None), "Against HP.");
    assert_eq!(
        result_message(&[kevin(34)], 4),
        "Kevin, SP 34 of 40. 4 interrogations left."
    );
    assert_eq!(
        result_message(&[kevin(0)], 0),
        "Kevin, SP 0 of 40. Interrogation complete. No interrogations left. Fight a battle to get more."
    );
}

#[test]
fn interrogation_result_waits_for_the_games_message() {
    let mut watch = ResultWatch::default();
    let due = |watch: &mut ResultWatch, frames: std::ops::Range<u64>, attempts, sp| {
        frames
            .filter(|frame| watch.observe(*frame, attempts, sp))
            .collect::<Vec<_>>()
    };
    assert!(due(&mut watch, 0..500, 5, 40).is_empty());
    assert!(due(&mut watch, 500..600, 4, 40).is_empty());
    assert_eq!(due(&mut watch, 600..2_000, 4, 34), vec![710]);
    assert_eq!(due(&mut watch, 2_000..3_000, 3, 34), vec![2_400]);
}

#[test]
fn a_repeated_notice_is_only_an_echo_for_a_moment() {
    let millis = Duration::from_millis;
    assert!(notice_is_echo(true, Some(millis(300))));
    assert!(!notice_is_echo(true, Some(millis(5_000))));
    assert!(!notice_is_echo(true, None));
    assert!(!notice_is_echo(false, Some(millis(300))));
}

#[test]
fn explanation_rows_lose_their_bullet_and_odd_letter() {
    assert_eq!(
        format_generic_menu_speech("\u{30FB}Make Citi}en", 3, 6, None),
        "Make Citizen, 4 of 6"
    );
}

#[test]
fn numbered_tutorial_pages_are_all_read() {
    let pages: [&[&str]; 9] = [
        &["There are several ways to fill up the", "Revenge Gauge."],
        &["1. You or your allies take damage."],
        &["2. Your allies are defeated."],
        &["3. You defeat an enemy that is in", "Revenge Mode."],
        &[
            "So when you're in Revenge Mode, you get",
            "the following benefits.",
        ],
        &["1. Your critical rate becomes 100％."],
        &["2. The SP cost for all skills becomes 1."],
        &["3. Reduce damage taken by 25％."],
        &["Wow! You can attack all you want, dood!"],
    ];
    let mut state = ActiveDialogueState::empty();
    let mut frame = 2;
    let mut spoken = Vec::new();
    for page in pages {
        // Each page is typed letter by letter, then waits for a key press.
        for row in 0..page.len() {
            let letters: Vec<char> = page[row].chars().collect();
            let pause = if row + 1 == page.len() { 30 } else { 0 };
            for typed in 1..=letters.len() + pause {
                let partial: String = letters.iter().take(typed).collect();
                let current: [String; 3] = std::array::from_fn(|index| match index {
                    _ if index < row => page[index].to_string(),
                    _ if index == row => {
                        decode_utf8_dialogue_text(partial.as_bytes()).unwrap_or_default()
                    }
                    _ => String::new(),
                });
                frame += 1;
                if current.iter().all(String::is_empty) {
                    continue;
                }
                update_active_dialogue_state(&mut state, 0x10000, frame, current);
                spoken.extend(take_stable_dialogue_announcement(&mut state, frame));
            }
        }
    }
    let expected: Vec<String> = pages.iter().map(|page| page.join(" ")).collect();
    assert_eq!(spoken, expected);
}

#[test]
fn reincarnation_rows_name_rank_points_and_cost() {
    assert_eq!(
        format_reincarnation_class("Fighter", 0, 3, true),
        "Fighter, rank 1 of 3. Current class."
    );
    assert_eq!(format_reincarnation_class("Maid", 0, 1, false), "Maid.");
    assert_eq!(
        format_reincarnation_capability("Average", 5, 120, Some(90), true),
        "Average. 5 bonus points. 120 Mana of 90. Not enough Mana."
    );
    assert_eq!(
        format_reincarnation_capability("Good-for-nothing", -1, 0, None, false),
        "Good-for-nothing. 1 penalty point. 0 Mana."
    );
}

#[test]
fn sub_class_details_connect_the_class_to_its_rank_title() {
    assert_eq!(
        name_sub_class_rank(Some("Kunoichi"), "Hanakage. Base stats: HP 19.".into()),
        "Kunoichi. Highest unlocked rank: Hanakage. Base stats: HP 19."
    );
    assert_eq!(
        name_sub_class_rank(Some("Maid"), "Maid. Base stats: HP 19.".into()),
        "Maid. Base stats: HP 19."
    );
    assert_eq!(
        name_sub_class_rank(Some("Mage"), "Mage Master. HP 19.".into()),
        "Mage. Highest unlocked rank: Mage Master. HP 19."
    );
    assert_eq!(name_sub_class_rank(None, "Angel.".into()), "Angel.");
}

#[test]
fn recruiter_color_and_personality_fields_are_not_mixed_up() {
    let editor = 0x1_09D8;
    assert_eq!(RECRUITER_COLOR_OFFSET, editor + 0x1_EC8C);
    assert_eq!(RECRUITER_PERSONALITY_OFFSET, editor + 0x1_EC90);
    assert_eq!(RECRUITER_COLOR_LIST_OFFSET, editor + 0x1_3B98);
}

#[test]
fn keys_meant_for_other_windows_do_not_count() {
    assert_eq!(key_state_that_counts(false, false, 0x8001), (0, false));
    // Held while coming back: ignored until it is let go.
    assert_eq!(key_state_that_counts(true, true, 0x8001), (0, true));
    assert_eq!(key_state_that_counts(true, true, 0), (0, false));
    assert_eq!(key_state_that_counts(true, false, 0x8001), (0x8001, false));
    assert_eq!(key_state_that_counts(true, false, 1), (1, false));
}
