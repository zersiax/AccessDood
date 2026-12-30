#![allow(non_snake_case)]
#![allow(non_camel_case_types)]

use core::arch::asm;
use core::ffi::{c_char, c_void};
use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::{CStr, CString};
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

mod dialogue_voice;

mod game_build;
mod game_text;

mod assembly_screens;
mod battle_attack_map;
mod battle_bonus;
mod battle_commands;
mod battle_cursor;
mod battle_events;
mod battle_footprint;
mod battle_forecast;
mod battle_map;
mod battle_panels;
mod battle_target_cycle;
mod battle_tower;
mod battle_units;
mod chara_board;
mod chara_world;
mod confirm_prompt;
mod details;
mod dialogue;
mod dialogue_ahead;
mod dialogue_speaker;
mod dimension_guide;
mod facilities;
mod geo_overview;
mod growth;
mod hook;
mod hub;
mod hub_probe;
mod hub_walk;
mod input;
mod interrogation;
mod items;
mod looks;
mod main_menu;
mod memory;
mod menu_registry;
mod opened_lists;
mod quest;
mod record_rows;
mod recruiter;
mod reincarnation;
mod screen_text;
mod session_log;
mod settings;
mod shop_details;
mod specialty_shops;
mod speech;
mod squad_shop;
mod status;
mod story_pictures;
mod strategy_assembly;
mod strings;
mod text_hooks;
mod views;
mod views_text;

use assembly_screens::*;
use battle_attack_map::*;
use battle_bonus::*;
use battle_commands::*;
use battle_cursor::*;
use battle_events::*;
use battle_footprint::*;
use battle_forecast::*;
use battle_map::*;
use battle_panels::*;
use battle_target_cycle::*;
use battle_tower::*;
use battle_units::*;
use chara_board::*;
use chara_world::*;
use confirm_prompt::*;
use details::*;
use dialogue::*;
use dialogue_ahead::*;
use dialogue_speaker::*;
use dimension_guide::*;
use facilities::*;
use game_text::*;
use geo_overview::*;
use growth::*;
use hook::*;
use hub::*;
use hub_probe::*;
use hub_walk::*;
use input::*;
use interrogation::*;
use items::*;
use looks::*;
use main_menu::*;
use memory::*;
use menu_registry::*;
use opened_lists::*;
use quest::*;
use record_rows::*;
use recruiter::*;
use reincarnation::*;
use screen_text::*;
use shop_details::*;
use specialty_shops::*;
use squad_shop::*;
use status::*;
use story_pictures::*;
use strategy_assembly::*;
use strings::*;
use text_hooks::*;
use views::*;
use views_text::*;

use session_log::SessionLog;
const DLL_PROCESS_ATTACH: u32 = 1;
const MAX_PATH: usize = 260;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const PAGE_NOACCESS: u32 = 0x01;
const PAGE_GUARD: u32 = 0x100;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_PRIVATE: u32 = 0x20000;
const D3D_DRIVER_TYPE_HARDWARE: u32 = 1;
const D3D11_SDK_VERSION: u32 = 7;
const DXGI_FORMAT_R8G8B8A8_UNORM: u32 = 28;
const DXGI_USAGE_RENDER_TARGET_OUTPUT: u32 = 0x20;
const DXGI_SWAP_EFFECT_DISCARD: u32 = 0;
const WM_DESTROY: u32 = 0x0002;
const VK_F4: i32 = 0x73;
const VK_F5: i32 = 0x74;
const VK_F6: i32 = 0x75;
const VK_SHIFT: i32 = 0x10;
const VK_F7: i32 = 0x76;
const VK_F8: i32 = 0x77;
const VK_F9: i32 = 0x78;
const VK_F10: i32 = 0x79;
const VK_F11: i32 = 0x7A;
const VK_F12: i32 = 0x7B;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
const NOTICE_ROW_TEXT_SIZE: usize = 0x80;
const NOTICE_ROW_STRIDE: usize = 0x2E8;
const NOTICE_STANDARD_MAX_ROWS: usize = 16;
const NOTICE_SPEECH_MAX_MESSAGES: usize = 64;
const NOTICE_SPEECH_MAX_BATCH_BYTES: usize =
    NOTICE_SPEECH_MAX_MESSAGES * NOTICE_STANDARD_MAX_ROWS * NOTICE_ROW_TEXT_SIZE;
const MENU_ENTRY_BASE_OFFSET: usize = 0xD8;
const MENU_ENTRY_STRIDE: usize = 0x10C;
const MENU_COMPACT_ROW_LEN: usize = 0x30;
const MENU_WIDE_ROW_LEN: usize = 0xB8;
const CHARACTER_RECORD_MAX_COUNT: i16 = 1_024;
const ITEM_INSTANCE_ID_OFFSET: usize = 0x128;
const ITEM_INSTANCE_RARITY_OFFSET: usize = 0x145;
const ITEM_INSTANCE_TYPE_OFFSET: usize = 0x146;
const ITEM_INSTANCE_INNOCENT_SLOT_COUNT_OFFSET: usize = 0x148;
const ITEM_INSTANCE_INNOCENT_BASE_OFFSET: usize = 0x04;
const ITEM_INSTANCE_INNOCENT_STRIDE: usize = 0x14;
const ITEM_INSTANCE_INNOCENT_ID_OFFSET: usize = 0x00;
const ITEM_INSTANCE_INNOCENT_VALUE_OFFSET: usize = 0x04;
const ITEM_INSTANCE_INNOCENT_STATE_OFFSET: usize = 0x13;
const ITEM_INSTANCE_MAX_INNOCENT_SLOTS: usize = 8;
const ITEM_INSTANCE_RECORD_SIZE: usize = 0x258;
const CHARACTER_EQUIPMENT_SLOT_COUNT: usize = 5;
const CHARACTER_MANA_OFFSET: usize = 0x2DF8;
const CHARACTER_EVILITY_LAST_INDEX_OFFSET: usize = 0x3030;
const CHARACTER_THROW_OFFSET: usize = 0x2E21;
const CHARACTER_APTITUDE_OFFSET: usize = 0x3068;
const MENU_SELECTED_FIELD_OFFSET: usize = 0x90;
const MENU_CONTROL_INPUT_GRACE_FRAMES: u64 = 12;
const DIMENSION_GUIDE_DUNGEON_CATALOG_STRIDE: usize = 0x80;
const DIMENSION_GUIDE_DUNGEON_NAME_OFFSET: usize = 0x29;
const INPUT_WATCH_KEYS: [(i32, &str); 58] = [
    (0x01, "MouseLeft"),
    (0x02, "MouseRight"),
    (0x04, "MouseMiddle"),
    (0x08, "Backspace"),
    (0x09, "Tab"),
    (0x0D, "Enter"),
    (0x10, "Shift"),
    (0x11, "Ctrl"),
    (0x12, "Alt"),
    (0x1B, "Escape"),
    (0x20, "Space"),
    (0x25, "Left"),
    (0x26, "Up"),
    (0x27, "Right"),
    (0x28, "Down"),
    (0x41, "A"),
    (0x42, "B"),
    (0x43, "C"),
    (0x44, "D"),
    (0x45, "E"),
    (0x46, "F"),
    (0x49, "I"),
    (0x4A, "J"),
    (0x4B, "K"),
    (0x4C, "L"),
    (0x51, "Q"),
    (0x53, "S"),
    (0x57, "W"),
    (0x58, "X"),
    (0x5A, "Z"),
    (0x60, "Num0"),
    (0x61, "Num1"),
    (0x62, "Num2"),
    (0x63, "Num3"),
    (0x64, "Num4"),
    (0x65, "Num5"),
    (0x66, "Num6"),
    (0x67, "Num7"),
    (0x68, "Num8"),
    (0x69, "Num9"),
    (0x6A, "NumMul"),
    (0x6B, "NumPlus"),
    (0x6D, "NumMinus"),
    (0x6E, "NumDecimal"),
    (0x6F, "NumDivide"),
    (0xBA, "Semicolon"),
    (0xBB, "Equals"),
    (0xBD, "Minus"),
    (0xBE, "Period"),
    (0xC3, "GamepadA"),
    (0xC4, "GamepadB"),
    (0xC5, "GamepadX"),
    (0xC7, "GamepadRightShoulder"),
    (0xC8, "GamepadLeftShoulder"),
    (0xCB, "GamepadDpadUp"),
    (0xCC, "GamepadDpadDown"),
    (0xCD, "GamepadDpadLeft"),
    (0xCE, "GamepadDpadRight"),
];
const GAME_RECORD_TABLE_PTR_OFFSET: usize = 0xA03808;
const STRINGLIST_TABLE_PTR_OFFSET: usize = 0xA03AF0;
const STRINGLIST_TABLE_COUNT_OFFSET: usize = 0xA03AF8;
const STRINGLIST_RECORD_STRIDE: usize = 0x1C0;
const STRING_LOOKUP_COUNT_OFFSET: usize = 0xA04DE8;
const STRING_LOOKUP_BASE_PTR_OFFSET: usize = 0xA04DF0;
const STRING_LOOKUP_ID_TABLE_OFFSET: usize = 0xA04DF8;
const STRING_LOOKUP_OFFSET_TABLE_OFFSET: usize = 0xA04E00;
const STRING_LOOKUP_RECORD_STRIDE: usize = 0x2C;
const DIALOGUE_LINE_STRIDE: usize = 0xC0;
const DIALOGUE_ROW_COUNT: usize = 3;
const HUB_ACTOR_POOL_OFFSET: usize = 0x01BA_33B0;
const HUB_ACTOR_POOL_COUNT: usize = 256;
const HUB_ACTOR_STRIDE: usize = 0x1260;
const HUB_ACTOR_CHARACTER_PTR_OFFSET: usize = 0x240;
const HUB_ACTOR_FALLBACK_CHARACTER_ID_OFFSET: usize = 0x258;
const HUB_ACTOR_ACTIVE_OFFSET: usize = 0x2E8;
const HUB_ACTOR_EVENT_ID_OFFSET: usize = 0x410;
const HUB_CHARACTER_ID_OFFSET: usize = 0x2E04;
const FACILITY_COMMON_ROOT_PTR_OFFSET: usize = 0xBE_41B8;
const FACILITY_COMMON_LIST_OFFSET: usize = 0x1D38;
const FACILITY_COMMON_LABELS_OFFSET: usize = 0x5730;
const FACILITY_COMMON_LABEL_COUNT_OFFSET: usize = 0x695C;
const FACILITY_COMMON_LABEL_STRIDE: usize = 0x204;
const SHOP_BUY_ITEM_LIST_OFFSET: usize = 0x90;
const SHOP_SELL_ITEM_LIST_OFFSET: usize = 0x291F0;
const SHOP_MODE_OFFSET: usize = 0x52350;
const INNOCENT_SHOP_STATE_OFFSET: usize = 0x14;
const INNOCENT_SHOP_MANAGER_PTR_OFFSET: usize = 0x07B5_8ED8;
const INNOCENT_SHOP_ITEM_CONTROL_OFFSET: usize = 0x30;
const INNOCENT_SHOP_SELECTED_ITEM_OFFSET: usize = 0x2A270;
const INNOCENT_SHOP_SELECTION_STAGE_OFFSET: usize = 0x2A288;
const INNOCENT_SHOP_SELECTED_SLOT_OFFSET: usize = 0x2A290;
const SKILL_SHOP_STATE_OFFSET: usize = 0x14;
const SKILL_SHOP_STRENGTHEN_STATE: i32 = 5;
const SKILL_SHOP_STRENGTHEN_CONTROL_OFFSET: usize = 0xBD80;
const SKILL_SHOP_STRENGTHEN_COUNT_OFFSET: usize = 0xBD8C;
const SKILL_SHOP_STRENGTHEN_SELECTED_OFFSET: usize = 0xBE10;
const SKILL_SHOP_LEARN_EVILITY_STATE: i32 = 6;
const SKILL_SHOP_CONVERT_EVILITY_STATE: i32 = 8;
const SKILL_SHOP_EVILITY_CONTROL_OFFSET: usize = 0xFE70;
const SKILL_SHOP_EVILITY_COUNT_OFFSET: usize = 0xFE7C;
const SKILL_SHOP_EVILITY_SELECTED_OFFSET: usize = 0xFF00;
const FACILITY_INNER_SPEECH_POLL_INTERVAL_FRAMES: u64 = 2;
const STRATEGY_ASSEMBLY_STATE_OFFSET: usize = 0x14;
const STRATEGY_ASSEMBLY_BILL_LIST_STATE: i32 = 8;
const STRATEGY_ASSEMBLY_BILL_CONTROL_OFFSET: usize = 0x34_EE0;
const STRATEGY_ASSEMBLY_BILL_COUNT_OFFSET: usize = 0x34_EEC;
const STRATEGY_ASSEMBLY_BILL_SELECTED_OFFSET: usize = 0x34_F70;
const STRATEGY_ASSEMBLY_BILL_ROWS_OFFSET: usize = 0x34_FB8;
const STRATEGY_ASSEMBLY_BILL_ROW_STRIDE: usize = 0x10;
const STRATEGY_ASSEMBLY_SELECTED_CHARACTER_OFFSET: usize = 0xB_1608;
const STRATEGY_ASSEMBLY_WISH_COST_OFFSET: usize = 0x30;
const STRATEGY_ASSEMBLY_SENATOR_LIST_STATE: i32 = 9;
const STRATEGY_ASSEMBLY_SENATOR_RENDER_PATCH_LEN: usize = 15;
const STRATEGY_ASSEMBLY_SENATOR_CONTROL_OFFSET: usize = 0x35_FE0;
const STRATEGY_ASSEMBLY_SENATOR_COUNT_OFFSET: usize = 0x35_FEC;
const STRATEGY_ASSEMBLY_SENATOR_SELECTED_OFFSET: usize = 0x36_070;
const STRATEGY_ASSEMBLY_SENATOR_ROWS_OFFSET: usize = 0x36_0B8;
const STRATEGY_ASSEMBLY_SENATOR_ROW_STRIDE: usize = 0x18;
const STRATEGY_ASSEMBLY_SENATOR_MASTER_RECORD_STRIDE: usize = 0x130;
const STRATEGY_ASSEMBLY_SENATOR_MASTER_ID_OFFSET: usize = 0x04;
const STRATEGY_ASSEMBLY_UI_SNAPSHOT_SIZE: usize = 0xB4_CC8;
const STRATEGY_ASSEMBLY_ROOM_TARGET_SLOT_OFFSET: usize = 0x1994;
const CHEAT_SHOP_ADJUST_RENDER_PATCH_LEN: usize = 15;
const CHEAT_SHOP_STATE_OFFSET: usize = 0x14;
const CHEAT_SHOP_PAGE_OFFSET: usize = 0x8C68;
const CHEAT_SHOP_PAGE_COUNT: i32 = 4;
const CHEAT_SHOP_FIRST_CONTROL_OFFSET: usize = 0x88;
const CHEAT_SHOP_CONTROL_STRIDE: usize = 0x22F8;
const CHEAT_SHOP_ROW_STRIDE: usize = 0x10;
const CHEAT_SHOP_RECORD_VALUE_POINTER_OFFSET: usize = 0x228;
const SQUAD_SHOP_STATE_DISPATCH_PATCH_LEN: usize = 18;
const SQUAD_SHOP_STATE_OFFSET: usize = 0x14;
const SQUAD_SHOP_LIST_STATE: i32 = 4;
const SQUAD_SHOP_MEMBER_STATE: i32 = 5;
const SQUAD_SHOP_STRENGTHEN_STATE: i32 = 6;
const SQUAD_SHOP_LIST_SELECTED_OFFSET: usize = 0x2_09E8;
const SQUAD_SHOP_LIST_SCROLL_OFFSET: usize = 0x2_09EC;
const SQUAD_SHOP_MEMBER_COLUMN_OFFSET: usize = 0x2_09F0;
const SQUAD_SHOP_MEMBER_ROW_OFFSET: usize = 0x2_09F4;
const SQUAD_SHOP_ID_ARRAY_OFFSET: usize = 0x2_09F8;
const SQUAD_SHOP_COUNT_OFFSET: usize = 0x2_0A5C;
const SQUAD_SHOP_SELECTED_SQUAD_OFFSET: usize = 0x2_0A6C;
const SQUAD_SHOP_MEMBER_CANDIDATE_ACTIVE_OFFSET: usize = 0x2_0A70;
const SQUAD_SHOP_MEMBER_DETAIL_PAGE_OFFSET: usize = 0x2_0A74;
const SQUAD_SHOP_EFFECT_LIST_ACTIVE_OFFSET: usize = 0x2_57F9;
const SQUAD_SHOP_CHARACTER_CONTROL_OFFSET: usize = 0x80;
const SQUAD_SHOP_CHARACTER_COUNT_OFFSET: usize = 0x8C;
const SQUAD_SHOP_CHARACTER_SELECTED_OFFSET: usize = 0x110;
const SQUAD_SHOP_CHARACTER_ROWS_OFFSET: usize = 0x158;
const SQUAD_SHOP_CHARACTER_ROW_STRIDE: usize = 0xB8;
const SQUAD_SHOP_PRISONER_CONTROL_OFFSET: usize = 0xBD78;
const SQUAD_SHOP_PRISONER_COUNT_OFFSET: usize = 0xBD84;
const SQUAD_SHOP_PRISONER_SELECTED_OFFSET: usize = 0xBE08;
const SQUAD_SHOP_PRISONER_ROWS_OFFSET: usize = 0xBE50;
const SQUAD_SHOP_PRISONER_ROW_STRIDE: usize = 0xB8;
const SQUAD_SHOP_MAX_SQUADS: i32 = 25;
const SQUAD_GROUP_RECORD_STRIDE: usize = 0x444;
const SQUAD_GROUP_ID_OFFSET: usize = 0x00;
const SQUAD_GROUP_MAX_LEVEL_OFFSET: usize = 0x414;
const SQUAD_GROUP_LEVEL_THRESHOLD_OFFSET: usize = 0x418;
const SQUAD_PRISONER_BASE_STRENGTH_OFFSET: usize = 0x2DFC;
const SQUAD_PRISONER_BONUS_STRENGTH_OFFSET: usize = 0x2E00;
const RECRUITER_UI_MAX_LOGGED_WORD_DIFFS: usize = 256;
const RECRUITER_UI_MAX_LOGGED_POINTER_DIFFS: usize = 128;
const RECRUITER_WORKFLOW_ACTIVE_OFFSET: usize = 0x10;
const RECRUITER_WORKFLOW_PAGE_OFFSET: usize = 0x109E8;
const RECRUITER_WORKFLOW_PAGE_MIRROR_OFFSET: usize = 0x109EC;
const RECRUITER_WORKFLOW_NEXT_PAGE_OFFSET: usize = 0x10A08;
const RECRUITER_CLASS_SELECTED_OFFSET: usize = 0x10A5C;
const RECRUITER_CLASS_PACKED_ID_OFFSET: usize = 0x10E90;
const RECRUITER_CAPABILITY_LIST_OFFSET: usize = 0x155A8;
const RECRUITER_BONUS_LIST_OFFSET: usize = 0x178A0;
const RECRUITER_OPTIONAL_PAGE4_LIST_OFFSET: usize = 0x19B98;
const RECRUITER_OPTIONAL_PAGE5_LIST_OFFSET: usize = 0x1BE90;
const RECRUITER_COLOR_LIST_OFFSET: usize = 0x2_4570;
const RECRUITER_LIST_SELECTED_MIRROR_OFFSET: usize = 0x8C;
const RECRUITER_BONUS_ALLOCATION_OFFSET: usize = 0x2DF28;
const RECRUITER_BONUS_ALLOCATION_STRIDE: usize = 0x258;
const RECRUITER_BONUS_REMAINING_OFFSET: usize = 0x2F650;
const RECRUITER_MAX_LEVEL_OFFSET: usize = 0x2F654;
const RECRUITER_CONFIRM_YES_OFFSET: usize = 0x2F658;
const RECRUITER_CLASS_ID_OFFSET: usize = 0x2F65C;
const RECRUITER_CAPABILITY_OFFSET: usize = 0x2F660;
const RECRUITER_COLOR_OFFSET: usize = 0x2F664;
const RECRUITER_LEVEL_OFFSET: usize = 0x2F6A8;
const MAX_CHARACTER_RESOURCE: i64 = 9_999_999_999_999_999;
const CURRENT_MANA_WIDE_ROW_MAX_AGE_FRAMES: u64 = 8;
const QUEST_TOP_LEVEL_SELECTED_OFFSET: usize = 0x5C154;
const QUEST_MASTER_LIST_COUNT_OFFSET: usize = 0x5C158;
const QUEST_MASTER_LIST_SELECTED_OFFSET: usize = 0x5C15C;
const QUEST_STATUS_LIST_COUNT_OFFSET: usize = 0x5C160;
const QUEST_STATUS_LIST_SELECTED_OFFSET: usize = 0x5C164;
const QUEST_MASTER_DESCRIPTION_LANGUAGE_STRIDE: usize = 0x94;
const QUEST_MASTER_INLINE_TARGET_LANGUAGE_STRIDE: usize = 0x34;
const SETTINGS_UPDATE_PATCH_LEN: usize = 17;
const MAIN_MENU_STATE_DISPATCH_PATCH_LEN: usize = 14;
const STATUS_PAGE_CHARACTER_POINTER_OFFSET: usize = 0x90;
const STATUS_PAGE_TAB_OFFSET: usize = 0x1A0A8;
const STATUS_PAGE_SPECIAL_TABLE_PTR_OFFSET: usize = 0xA0_3868;
const STATUS_PAGE_SPECIAL_TABLE_COUNT_OFFSET: usize = 0xA0_3870;
const STATUS_PAGE_SPECIAL_RECORD_STRIDE: usize = 0x474;
const STATUS_PAGE_SQUAD_ID_OFFSET: usize = 0x30A0;
const EVILITY_MANAGEMENT_CHARACTER_POINTER_OFFSET: usize = 0x98;
const FACILITY_NONE: usize = 0;
const FACILITY_SHOP: usize = 1;
const FACILITY_RECRUITER: usize = 2;
const FACILITY_HOSPITAL: usize = 3;
const FACILITY_QUEST: usize = 4;
const FACILITY_SETTINGS: usize = 5;
const FACILITY_INNOCENT_SHOP: usize = 6;
const FACILITY_SKILL_SHOP: usize = 7;
const FACILITY_STRATEGY_ASSEMBLY: usize = 8;
const FACILITY_CHEAT_SHOP: usize = 9;
const FACILITY_SQUAD_SHOP: usize = 10;
const BATTLE_CURSOR_UPDATE_PATCH_LEN: usize = 15;
const BATTLE_BONUS_SCREEN_INIT_PATCH_LEN: usize = 16;
const BATTLE_BONUS_COMMIT_PATCH_LEN: usize = 18;
const BATTLE_GLOBAL_PROBE_POLL_INTERVAL_FRAMES: u64 = 12;
const BATTLE_FORECAST_BUILD_PATCH_LEN: usize = 15;
const BATTLE_ACTIVE_STATE_PTR_OFFSET: usize = 0x07B5_8E70;
const BATTLE_MANAGER_KIND_OFFSET: usize = 0x84;
const BATTLE_ACTIVE_UNIT_INDEX_OFFSET: usize = 0xB8;
const BATTLE_PREVIOUS_UNIT_INDEX_OFFSET: usize = 0xBC;
const BATTLE_MANAGER_GRID_OFFSET: usize = 0xF6C;
const BATTLE_RESOLUTION_SOURCE_COUNT_OFFSET: usize = 0x1310;
const BATTLE_RESOLUTION_TARGET_ROWS_OFFSET: usize = 0x1318;
const BATTLE_RESOLUTION_TARGET_COUNT_OFFSET: usize = 0x27318;
const BATTLE_RESOLUTION_TAIL_OFFSET: usize = 0x2766C;
const BATTLE_RESOLUTION_ACTION_ID_OFFSET: usize = 0x27670;
const BATTLE_RESOLUTION_ACTION_RECORD_PTR_OFFSET: usize = 0x27678;
const GAME_SCENE_KIND_GLOBAL_OFFSET: usize = 0x0557_4AAF;
const BATTLE_CAMERA_PRESET_GLOBAL_OFFSET: usize = 0x06A0_D000;
const BATTLE_CURSOR_WORLD_X_GLOBAL_OFFSET: usize = 0x01E2_CD68;
const BATTLE_CURSOR_WORLD_HEIGHT_GLOBAL_OFFSET: usize = 0x01E2_CD6C;
const BATTLE_CURSOR_WORLD_Y_GLOBAL_OFFSET: usize = 0x01E2_CD70;
const BATTLE_TILE_HEIGHT_OFFSET: usize = 0x00B6_6A30;
const BATTLE_TILE_FLAGS_OFFSET: usize = 0x00B7_6A30;
const BATTLE_TILE_SURFACE_OFFSET: usize = 0x00B7_AA30;
const BATTLE_TILE_WORLD_SIZE_OFFSET: usize = 0x0099_13E4;
const BATTLE_GRID_SIDE: usize = 128;
const BATTLE_ACTOR_WORLD_X_OFFSET: usize = 0x08;
const BATTLE_ACTOR_WORLD_Y_OFFSET: usize = 0x10;
const BATTLE_ACTOR_FACING_ANGLE_OFFSET: usize = 0x2C2;

const BATTLE_CHARACTER_NAME_OFFSET: usize = 0xBC8;
const BATTLE_CHARACTER_CLASS_NAME_OFFSET: usize = 0xBFC;
const BATTLE_CHARACTER_CURRENT_HP_OFFSET: usize = 0x2CC8;
const BATTLE_CHARACTER_CURRENT_SP_OFFSET: usize = 0x2CD0;
const BATTLE_CHARACTER_MAX_HP_OFFSET: usize = 0x2CD8;
const BATTLE_CHARACTER_MAX_SP_OFFSET: usize = 0x2CE0;
const BATTLE_CHARACTER_LEVEL_OFFSET: usize = 0x2DFC;
const BATTLE_CHARACTER_FACTION_OFFSET: usize = 0x2E32;
const BATTLE_UI_ROOT_OFFSET: usize = 0x9078;
const BATTLE_COMMAND_MANAGER_KIND: i32 = 10;
const BATTLE_MOVE_TARGET_MANAGER_KIND: i32 = 20;
const BATTLE_ACTION_TARGET_MANAGER_KIND: i32 = 30;
const BATTLE_DEPLOY_MANAGER_KIND: i32 = 50;
const BATTLE_SKILL_LIST_MANAGER_KIND: i32 = 60;
const BATTLE_SKILL_TARGET_MANAGER_KIND: i32 = 62;
const BATTLE_ITEM_LIST_MANAGER_KIND: i32 = 70;
const BATTLE_LIFT_TARGET_MANAGER_KIND: i32 = 130;
const BATTLE_THROW_TARGET_MANAGER_KIND: i32 = 132;
const BATTLE_MAIN_MENU_MANAGER_KIND: i32 = 100;
const BATTLE_COMMAND_SELECTED_OFFSET: usize = 0x66F8;
const BATTLE_COMMAND_AVAILABILITY_OFFSET: usize = 0x66FC;

const BATTLE_MAIN_MENU_SELECTED_OFFSET: usize = 0x31A8;
const BATTLE_CONTEXT_HELP_OFFSET: usize = 0x8770C;
const BATTLE_DEPLOY_MANAGER_PTR_OFFSET: usize = 0x108;
const BATTLE_DEPLOY_UI_PTR_OFFSET: usize = 0x118;
const S_OK: i32 = 0;
type Bool = i32;
type Dword = u32;
type Hmodule = *mut c_void;
type Hwnd = *mut c_void;
type Lpvoid = *mut c_void;
type Lpcstr = *const c_char;
type Lpcwstr = *const u16;
type Hresult = i32;
type PresentFn = unsafe extern "system" fn(*mut c_void, u32, u32) -> Hresult;
type MenuSelectedRowFn = unsafe extern "system" fn(usize) -> usize;
type FacilityUiFn = unsafe extern "system" fn(usize);
type D3D11CreateDeviceAndSwapChainFn = unsafe extern "system" fn(
    *mut c_void,
    u32,
    Hmodule,
    u32,
    *const u32,
    u32,
    u32,
    *const DxgiSwapChainDesc,
    *mut *mut c_void,
    *mut *mut c_void,
    *mut u32,
    *mut *mut c_void,
) -> Hresult;
type WndProc = unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize;
#[repr(C)]
struct WndClassW {
    style: u32,
    lpfnWndProc: Option<WndProc>,
    cbClsExtra: i32,
    cbWndExtra: i32,
    hInstance: Hmodule,
    hIcon: *mut c_void,
    hCursor: *mut c_void,
    hbrBackground: *mut c_void,
    lpszMenuName: Lpcwstr,
    lpszClassName: Lpcwstr,
}

#[repr(C)]
struct DxgiRational {
    Numerator: u32,
    Denominator: u32,
}

#[repr(C)]
struct DxgiModeDesc {
    Width: u32,
    Height: u32,
    RefreshRate: DxgiRational,
    Format: u32,
    ScanlineOrdering: u32,
    Scaling: u32,
}

#[repr(C)]
struct DxgiSampleDesc {
    Count: u32,
    Quality: u32,
}

#[repr(C)]
struct DxgiSwapChainDesc {
    BufferDesc: DxgiModeDesc,
    SampleDesc: DxgiSampleDesc,
    BufferUsage: u32,
    BufferCount: u32,
    OutputWindow: Hwnd,
    Windowed: Bool,
    SwapEffect: u32,
    Flags: u32,
}

#[repr(C)]
struct MemoryBasicInformation {
    BaseAddress: *mut c_void,
    AllocationBase: *mut c_void,
    AllocationProtect: u32,
    PartitionId: u16,
    RegionSize: usize,
    State: u32,
    Protect: u32,
    Type: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MenuItem {
    index: u32,
    label: String,
    flags: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuControlLayout {
    Unknown,
    Captured,
    Standard,
    Compact,
    Wide,
    Custom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuControlAccessSource {
    Setter,
    Update,
    SelectedCompactRow,
    SelectedWideRow,
}

#[derive(Clone, Copy)]
struct MenuControlAccess {
    frame: u64,
    call: u64,
    control: usize,
    selected: i32,
    generation: u64,
    row: usize,
    source: MenuControlAccessSource,
}

#[derive(Clone)]
struct MenuRowGroupAccess {
    frame: u64,
    call: u64,
    group: usize,
    selected: i32,
    count: i32,
    label: String,
    generation: u64,
}

struct MenuRowGroupCache {
    group: usize,
    last_selected: i32,
    last_announced_selected: i32,
    last_label: String,
    last_announced_label: String,
    last_seen_frame: u64,
}

struct MenuCache {
    menu: usize,
    identity: usize,
    items: Vec<MenuItem>,
    layout: MenuControlLayout,
    last_selected: i32,
    last_announced_selected: i32,
    last_seen_frame: u64,
    last_access_frame: u64,
    last_access_call: u64,
    last_access_generation: u64,
    last_access_row: usize,
    last_access_source: MenuControlAccessSource,
    last_row_refresh_generation: u64,
    last_layout_log_frame: u64,
    last_layout_log_count: i32,
    discovered_by_access_hook: bool,
    captured_by_add: bool,
}

impl MenuCache {
    fn captured(menu: usize, frame: u64, identity: usize, selected: i32) -> Self {
        Self {
            menu,
            identity,
            items: Vec::new(),
            layout: MenuControlLayout::Captured,
            last_selected: selected,
            last_announced_selected: selected,
            last_seen_frame: frame,
            last_access_frame: 0,
            last_access_call: 0,
            last_access_generation: 0,
            last_access_row: 0,
            last_access_source: MenuControlAccessSource::Setter,
            last_row_refresh_generation: 0,
            last_layout_log_frame: 0,
            last_layout_log_count: i32::MIN,
            discovered_by_access_hook: false,
            captured_by_add: true,
        }
    }

    fn discovered(menu: usize, frame: u64, identity: usize) -> Self {
        Self {
            menu,
            identity,
            items: Vec::new(),
            layout: MenuControlLayout::Unknown,
            last_selected: i32::MIN,
            last_announced_selected: i32::MIN,
            last_seen_frame: frame,
            last_access_frame: 0,
            last_access_call: 0,
            last_access_generation: 0,
            last_access_row: 0,
            last_access_source: MenuControlAccessSource::Setter,
            last_row_refresh_generation: 0,
            last_layout_log_frame: 0,
            last_layout_log_count: i32::MIN,
            discovered_by_access_hook: true,
            captured_by_add: false,
        }
    }

    fn reset_for_identity(&mut self, identity: usize, frame: u64) {
        self.identity = identity;
        self.items.clear();
        self.layout = MenuControlLayout::Unknown;
        self.last_selected = i32::MIN;
        self.last_announced_selected = i32::MIN;
        self.last_seen_frame = frame;
        self.last_access_frame = 0;
        self.last_access_call = 0;
        self.last_access_generation = 0;
        self.last_access_row = 0;
        self.last_access_source = MenuControlAccessSource::Setter;
        self.last_row_refresh_generation = 0;
        self.last_layout_log_frame = 0;
        self.last_layout_log_count = i32::MIN;
        self.discovered_by_access_hook = true;
        self.captured_by_add = false;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MenuSpeechCandidate {
    control: usize,
    selected: i32,
    count: i32,
    label: String,
    compact: bool,
    priority: u8,
    access_call: u64,
    generation: u64,
    input_frame: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MenuDetailAnnouncement {
    control: usize,
    detail: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct FacilityCommonHelpObservation {
    common_root: usize,
    text: Option<String>,
    last_change_frame: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ManaQuerySelection {
    character: usize,
    name: String,
    source: &'static str,
}

#[derive(Clone, PartialEq, Eq)]
struct FacilityProbeSnapshot {
    kind: usize,
    common_root: usize,
    list_count: i32,
    label_count: i32,
    selected: i32,
    labels: Vec<String>,
    facility_root: usize,
    root_fields: Vec<(usize, i32)>,
    control_ptr: usize,
    control_fields: Vec<(usize, i32)>,
    selected_record: usize,
    record_fields: Vec<(usize, i32)>,
    record_ascii: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BattleItemFocus {
    manager: usize,
    control: usize,
    last_seen_frame: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ShopSpeechSnapshot {
    root: usize,
    mode: i32,
    category: i32,
    control: usize,
    selected: i32,
    count: i32,
    physical_index: i32,
    item_record: usize,
    item_master: usize,
    label: String,
    price: i64,
    description: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct InnocentShopSpeechSnapshot {
    root: usize,
    manager: usize,
    control: usize,
    item_selected: i32,
    item_count: i32,
    physical_index: i32,
    item_record: usize,
    item_master: usize,
    item_label: String,
    /// Choosing an item, not yet one of its slots.
    browsing: bool,
    /// `None` when the item's Innocents could not be read.
    innocents: Option<Vec<ItemInnocentDetail>>,
    selection_stage: i32,
    slot_selected: i32,
    slot_count: i32,
    innocent_id: u32,
    innocent_name: Option<String>,
    innocent_value: Option<i32>,
    subdued: Option<bool>,
    innocent_description: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SkillShopListKind {
    StrengthenSkill,
    LearnEvility,
    ConvertEvility,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SkillShopEnhancementMenuSnapshot {
    control: usize,
    selected: i32,
    count: i32,
    label: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SkillShopEnhancementDetail {
    power_level: u8,
    area_level: u8,
    next_power_cost: Option<u32>,
    next_area_cost: Option<u32>,
    current_mana: u32,
    /// SP cost now, one enhancement higher and one lower.
    sp_cost: [Option<i64>; 3],
    /// The tiles the skill hits, and how far away it can be aimed.
    shape: Option<String>,
    menu: Option<SkillShopEnhancementMenuSnapshot>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SkillShopSpeechSnapshot {
    root: usize,
    state: i32,
    kind: SkillShopListKind,
    character: usize,
    character_name: String,
    control: usize,
    selected: i32,
    count: i32,
    source_record: usize,
    catalog_record: usize,
    record_id: u32,
    label: String,
    description: String,
    enhancement: Option<SkillShopEnhancementDetail>,
    evility: Option<SkillShopEvilityDetail>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StrategyAssemblySpeechSnapshot {
    root: usize,
    state: i32,
    control: usize,
    selected: i32,
    count: i32,
    record: usize,
    record_id: i32,
    status_code: i32,
    label: String,
    description: String,
    cost: u32,
    current_mana: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StrategyAssemblySenatorSpeechSnapshot {
    root: usize,
    state: i32,
    control: usize,
    selected: i32,
    count: i32,
    roster_record: usize,
    senator_id: u16,
    master_record: usize,
    name_kind: u8,
    class_rank: u8,
    preference: u8,
    label: String,
    class_label: String,
    preference_text: String,
    description: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum StrategyAssemblyRoomActionSpeechSnapshot {
    Menu {
        root: usize,
        state: i32,
        selected: i32,
        count: i32,
        string_id: u32,
        label: String,
    },
    Payment {
        root: usize,
        state: i32,
        amount: i64,
        current_hl: i64,
        selected_digit: i32,
        approval_rate: Option<u32>,
        label: String,
        approval_label: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CheatShopSpeechSnapshot {
    root: usize,
    state: i32,
    page: i32,
    control: usize,
    selected: i32,
    count: i32,
    record: usize,
    value_pointer: usize,
    setting_index: Option<usize>,
    value: u16,
    label: String,
    description: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SquadShopViewKind {
    SquadList,
    MemberSlot,
    CharacterCandidates,
    LevelEffects,
    Strengthen,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SquadShopSpeechSnapshot {
    root: usize,
    state: i32,
    view: SquadShopViewKind,
    squad_position: i32,
    squad_count: i32,
    squad_id: u32,
    group_id: u32,
    master_record: usize,
    name: String,
    summary: String,
    current_level: u8,
    max_level: u8,
    progress: u32,
    contributed_prisoners: u32,
    current_threshold: u32,
    next_threshold: Option<u32>,
    current_capacity: u8,
    max_capacity: u8,
    member_names: Vec<String>,
    selected_slot: Option<usize>,
    selected: Option<i32>,
    count: Option<i32>,
    character: Option<usize>,
    character_name: Option<String>,
    prisoner_contribution: Option<u32>,
    prisoner_tripled: bool,
    current_effect: String,
    level_effects: Vec<String>,
    detail_page: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ItemInnocentDetail {
    name: String,
    value: i32,
    subdued: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CharacterStatusDetail {
    name: String,
    class_name: Option<String>,
    level: i16,
    current_hp: i64,
    current_sp: i64,
    stats: [i64; 8],
    movement: [u8; 6],
    elemental_resistances: [i8; 4],
    weapon_resistances: [i32; 8],
    weapon_masteries: Vec<CharacterWeaponMasteryDetail>,
    aptitudes: [i16; 8],
    equipment: Vec<Option<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CharacterWeaponMasteryDetail {
    weapon_index: u8,
    grade: i16,
    level: u8,
    progress: Option<(i32, i32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RecordPanelKind {
    QuestAccept,
    QuestReview,
    Settings,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RecordPanelSpeechSnapshot {
    kind: RecordPanelKind,
    root: usize,
    context: i32,
    context_count: i32,
    control: usize,
    selected: i32,
    count: i32,
    source_record: usize,
    catalog_record: usize,
    record_id: i32,
    label: String,
    description: String,
    setting_id: Option<i32>,
    value: Option<i32>,
    /// The current choice as the screen shows it.
    value_text: Option<String>,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleUnitProbe {
    slot: usize,
    actor: usize,
    character: usize,
    character_id: i32,
    class_id: i16,
    faction: u8,
    level: i16,
    throw_range: u8,
    world_bits: [u32; 3],
    tile_x: i32,
    tile_y: i32,
    tile_height: i16,
    facing_angle: i16,
    geo_symbol: bool,
    geo_color: Option<BattleGeoColor>,
    geo_effect_id: i16,
    flag_block: [u64; 4],
    current_hp: i64,
    max_hp: i64,
    current_sp: i64,
    max_sp: i64,
    revenge_gauge: i16,
    conditions: u8,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleGridProbe {
    pointer: usize,
    hash: u64,
    histogram: Vec<(i32, usize)>,
    samples: Vec<(i16, i16, i32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BattleForecastResource {
    Hp,
    Sp,
}

impl BattleForecastResource {
    fn label(self) -> &'static str {
        match self {
            Self::Hp => "HP",
            Self::Sp => "SP",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BattleForecastTarget {
    slot: i16,
    hit_chance: Option<u8>,
    delta: i64,
    resource: BattleForecastResource,
    roll_state: i32,
    tile_x: i16,
    tile_y: i16,
    relation: i32,
    positional: i32,
    accuracy_modifier: i16,
    flags: [u8; 16],
    max_hp: i64,
    current_hp: i64,
    max_sp: i64,
    current_sp: i64,
    character_id: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BattleForecastSnapshot {
    ui: usize,
    source_context: usize,
    context: usize,
    hook_frame: u64,
    limit_to_seven: bool,
    source_count: i16,
    source_slots: Vec<i16>,
    target_count: i16,
    ui_target_count: i16,
    action_id: i32,
    action_record: usize,
    targets: Vec<BattleForecastTarget>,
    tail: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BattleForecastTargetScope {
    SelectedActor,
    // Skills and items publish the complete set affected by the current area.
    ExactResolvedSet,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleProbeSnapshot {
    root: usize,
    cursor_x: i32,
    cursor_y: i32,
    cursor_world_bits: [u32; 3],
    cursor_height: i16,
    tile_flags: u8,
    tile_flags_grid: BattleGridProbe,
    active_state: usize,
    manager_kind: i32,
    active_unit: i32,
    previous_unit: i32,
    action: usize,
    resolution_first_source: i16,
    resolution_source_count: i16,
    resolution_first_target: i16,
    resolution_target_count: i16,
    resolution_action_id: i32,
    resolution_action_record: usize,
    resolution_tail: [u32; 8],
    manager_header: [u8; 64],
    scene_kind: u8,
    base_panel: bool,
    hovered_slots: Vec<usize>,
    camera_preset: i32,
    state_global: i32,
    input_flag: u8,
    grid: BattleGridProbe,
    units: Arc<Vec<BattleUnitProbe>>,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleHudProbeSnapshot {
    root: usize,
    state: i32,
    flags: [u8; 16],
    selected_unit: i32,
    detail_index: i32,
    display_mode: i32,
    target_list: usize,
    target_count: i16,
    target_unit: i32,
    target_indices: Vec<i16>,
    ui_pointers: [usize; 3],
    active_state: usize,
    active_unit: i32,
    camera_preset: i32,
    state_global: i32,
    input_flag: u8,
    units: Arc<Vec<BattleUnitProbe>>,
}

struct BattleUiMemorySnapshot {
    manager: usize,
    bytes: Vec<u8>,
}

struct RecruiterUiMemorySnapshot {
    root: usize,
    bytes: Vec<u8>,
}

struct FacilityInnerUiMemorySnapshot {
    kind: usize,
    root: usize,
    bytes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CharactersPopupSpeechSnapshot {
    root: usize,
    selected: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ItemCommandSpeechSnapshot {
    root: usize,
    selected: i32,
    label_id: u32,
    help_id: u32,
    unavailable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StatusPageSpeechSnapshot {
    root: usize,
    character: usize,
    tab: i32,
    focused_index: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StatusPageDetailBuffer {
    root: usize,
    character: usize,
    messages: [String; 3],
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EvilityManagementSpeechSnapshot {
    root: usize,
    character: usize,
    filter: i32,
    index: i32,
    count: i32,
    evility_id: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EquipmentSpeechSnapshot {
    root: usize,
    slot: i32,
    item_id: u32,
    label: String,
}

#[derive(Clone, PartialEq, Eq)]
struct RecruiterSpeechSnapshot {
    root: usize,
    page: i32,
    selected: i32,
    message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ContextDetailProvider {
    RecruiterClass,
    ShopItem,
    InnocentShop,
    SkillShop,
    StrategyAssembly,
    AssemblyClass,
    CheatShop,
    SquadShop,
    Interrogation,
    EquipmentItem,
    ItemsScreen,
    BattleItem,
    BattleBonusList,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ContextDetailAnnouncement {
    provider: ContextDetailProvider,
    message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RecruiterUiWordDiff {
    score: u8,
    offset: usize,
    old: i32,
    new: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RecruiterUiPointerDiff {
    offset: usize,
    old: u64,
    new: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct RecruiterUiMemoryDiff {
    changed_words: usize,
    changed_chunks: Vec<usize>,
    word_diffs: Vec<RecruiterUiWordDiff>,
    pointer_diffs: Vec<RecruiterUiPointerDiff>,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleCommandSpeechSnapshot {
    manager: usize,
    selected: i32,
    label: &'static str,
    unavailable: bool,
    /// ID and level of the main and sub weapon, on the Attack row only.
    weapons: Option<[(u32, i16); 2]>,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleMainMenuSpeechSnapshot {
    manager: usize,
    selected: i32,
    label: String,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleSkillSpeechSnapshot {
    manager: usize,
    controller: usize,
    selected: i32,
    count: i32,
    skill_record: usize,
    unavailable: bool,
    cost: u64,
    current_sp: i64,
    name: String,
    help: String,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleSkillRangeTypeSpeechSnapshot {
    manager: usize,
    controller: usize,
    selected: i32,
    count: i32,
    casting_range: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BattleAttackMapCell {
    relative_x: i8,
    relative_y: i8,
    cell_type: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BattleAttackMapPattern {
    id: u32,
    cells: Vec<BattleAttackMapCell>,
    rotatable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BattleFootprintExplorerGrid {
    pattern_id: u32,
    orientation: u8,
    anchor_x: i32,
    anchor_y: i32,
    cursor_x: i32,
    cursor_y: i32,
    minimum_x: i32,
    maximum_x: i32,
    minimum_y: i32,
    maximum_y: i32,
    affected_panels: Vec<(i32, i32)>,
}

#[derive(Clone)]
struct BattleFootprintExplorerState {
    manager: usize,
    target_context: Option<BattleTargetContext>,
    resolved_target_slots: Option<Vec<i16>>,
    grid: BattleFootprintExplorerGrid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BattleFootprintExplorerOpenOutcome {
    Opened,
    NotApplicable,
    Unavailable(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct BattleSkillTargetSpeechSnapshot {
    attack_map_id: Option<u32>,
    orientation: Option<u8>,
    resolved_target_slots: Option<Vec<i16>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BattleTargetContext {
    SpecialSkill,
    Item,
    Overload,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleCursorSpeechSnapshot {
    manager: usize,
    manager_kind: i32,
    cursor_x: i32,
    cursor_y: i32,
    geo_panel: Option<BattleGeoColor>,
    target_slot: i32,
    target_status: String,
    target_context: Option<BattleTargetContext>,
    skill_target: BattleSkillTargetSpeechSnapshot,
    throw_grid_code: Option<i16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BattleFreeMapCursorBaseline {
    manager: usize,
    cursor_x: i32,
    cursor_y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BattleCursorRuntimeObservation {
    manager: usize,
    manager_kind: i32,
    cursor: Option<(i32, i32)>,
    scene_kind: u8,
    camera_preset: i32,
}

#[derive(Default)]
struct BattleCursorSpeechState {
    spoken: Option<BattleCursorSpeechSnapshot>,
    pending: Option<(BattleCursorSpeechSnapshot, u64)>,
    free_map_baseline: Option<BattleFreeMapCursorBaseline>,
    target_context_manager: usize,
    target_context: Option<BattleTargetContext>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BattleFacingSpeechSnapshot {
    manager: usize,
    slot: usize,
    character: usize,
    orientation: u8,
}

#[derive(Default)]
struct BattleFacingSpeechState {
    current: Option<BattleFacingSpeechSnapshot>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BattleTileNarration {
    RegularMap,
    RegularTarget,
    Advanced,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum BattleGeoColor {
    Red,
    Green,
    Blue,
    Yellow,
    Purple,
    Cyan,
}

impl BattleGeoColor {
    fn from_runtime(value: u8) -> Option<Self> {
        match value {
            1 => Some(Self::Red),
            2 => Some(Self::Green),
            3 => Some(Self::Blue),
            4 => Some(Self::Yellow),
            5 => Some(Self::Purple),
            6 => Some(Self::Cyan),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Red => "Red",
            Self::Green => "Green",
            Self::Blue => "Blue",
            Self::Yellow => "Yellow",
            Self::Purple => "Purple",
            Self::Cyan => "Cyan",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BattleBasePanelLocation {
    manager: usize,
    cursor_x: i32,
    cursor_y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BattleUnitCycleKind {
    Ally,
    Enemy,
}

impl BattleUnitCycleKind {
    fn key_label(self) -> &'static str {
        match self {
            Self::Ally => "Z",
            Self::Enemy => "X",
        }
    }

    fn faction(self) -> u8 {
        match self {
            Self::Ally => 0,
            Self::Enemy => 1,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct BattleMapDirectionSpeechRequest {
    manager: usize,
    origin_x: i32,
    origin_y: i32,
    requested_frame: u64,
    expires_frame: u64,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleResultUnitState {
    character: usize,
    character_id: i32,
    faction: u8,
    name: String,
    current_hp: i64,
    max_hp: i64,
    current_sp: i64,
    max_sp: i64,
    level: i16,
    conditions: u8,
    tile_x: i32,
    tile_y: i32,
}

#[derive(Clone, PartialEq, Eq)]
struct PendingBattleHpSpeech {
    slot: usize,
    character: usize,
    character_id: i32,
    faction: u8,
    name: String,
    start_hp: i64,
    start_max_hp: i64,
    current_hp: i64,
    max_hp: i64,
    start_sp: i64,
    start_max_sp: i64,
    current_sp: i64,
    max_sp: i64,
    start_level: i16,
    level: i16,
    start_conditions: u8,
    conditions: u8,
    last_change_frame: u64,
}

#[derive(Default)]
struct BattleResultSpeechState {
    manager: usize,
    units: HashMap<usize, BattleResultUnitState>,
    pending: HashMap<usize, PendingBattleHpSpeech>,
}

#[derive(Clone, PartialEq, Eq)]
struct PendingBattleEnemyMovementSpeech {
    slot: usize,
    character: usize,
    character_id: i32,
    name: String,
    origin_x: i32,
    origin_y: i32,
    destination_x: i32,
    destination_y: i32,
    last_change_frame: u64,
}

#[derive(Default)]
struct BattleEnemyMovementSpeechState {
    manager: usize,
    units: HashMap<usize, BattleResultUnitState>,
    pending: HashMap<usize, PendingBattleEnemyMovementSpeech>,
}

#[derive(Clone)]
struct BattleUnitProbeCache {
    frame: u64,
    base: usize,
    manager: usize,
    units: Arc<Vec<BattleUnitProbe>>,
}

#[derive(Clone)]
struct BattleUnitIdentityCacheEntry {
    character: usize,
    character_id: i32,
    name: String,
    class_name: Option<String>,
}

#[derive(Default)]
struct BattleUnitIdentityCache {
    manager: usize,
    entries: HashMap<usize, BattleUnitIdentityCacheEntry>,
}

#[derive(Clone, Copy)]
struct BattleMovementRangeCache {
    manager: usize,
    active_unit: i32,
    movement: i32,
}

#[derive(Clone, PartialEq, Eq)]
struct BattleDeploySpeechSnapshot {
    manager: usize,
    controller: usize,
    selected: i32,
    count: i32,
    source_index: i32,
    character: usize,
    unavailable: bool,
}

#[link(name = "kernel32")]
extern "system" {
    fn CloseHandle(hObject: *mut c_void) -> Bool;
    fn CreateThread(
        lpThreadAttributes: *mut c_void,
        dwStackSize: usize,
        lpStartAddress: unsafe extern "system" fn(*mut c_void) -> Dword,
        lpParameter: *mut c_void,
        dwCreationFlags: Dword,
        lpThreadId: *mut Dword,
    ) -> *mut c_void;
    fn DisableThreadLibraryCalls(hLibModule: Hmodule) -> Bool;
    fn GetModuleFileNameW(hModule: Hmodule, lpFilename: *mut u16, nSize: Dword) -> Dword;
    fn GetLocalTime(lpSystemTime: *mut SystemTime);
    fn GetModuleHandleW(lpModuleName: Lpcwstr) -> Hmodule;
    fn GetCurrentProcess() -> *mut c_void;
    fn GetCurrentProcessId() -> u32;
    fn GetProcAddress(hModule: Hmodule, lpProcName: Lpcstr) -> *mut c_void;
    fn LoadLibraryW(lpLibFileName: Lpcwstr) -> Hmodule;
    fn MultiByteToWideChar(
        CodePage: u32,
        dwFlags: u32,
        lpMultiByteStr: *const c_char,
        cbMultiByte: i32,
        lpWideCharStr: *mut u16,
        cchWideChar: i32,
    ) -> i32;
    fn ReadProcessMemory(
        hProcess: *mut c_void,
        lpBaseAddress: *const c_void,
        lpBuffer: *mut c_void,
        nSize: usize,
        lpNumberOfBytesRead: *mut usize,
    ) -> Bool;
    fn Sleep(dwMilliseconds: Dword);
    fn VirtualAlloc(
        lpAddress: *mut c_void,
        dwSize: usize,
        flAllocationType: Dword,
        flProtect: Dword,
    ) -> *mut c_void;
    fn VirtualProtect(
        lpAddress: *mut c_void,
        dwSize: usize,
        flNewProtect: Dword,
        lpflOldProtect: *mut Dword,
    ) -> Bool;
    fn K32QueryWorkingSetEx(hProcess: *mut c_void, pv: *mut WorkingSetPage, cb: Dword) -> Bool;
    fn VirtualQuery(
        lpAddress: *const c_void,
        lpBuffer: *mut MemoryBasicInformation,
        dwLength: usize,
    ) -> usize;
    fn FlushInstructionCache(
        hProcess: *mut c_void,
        lpBaseAddress: *const c_void,
        dwSize: usize,
    ) -> Bool;
}

#[link(name = "user32")]
extern "system" {
    fn CreateWindowExW(
        dwExStyle: Dword,
        lpClassName: Lpcwstr,
        lpWindowName: Lpcwstr,
        dwStyle: Dword,
        X: i32,
        Y: i32,
        nWidth: i32,
        nHeight: i32,
        hWndParent: Hwnd,
        hMenu: *mut c_void,
        hInstance: Hmodule,
        lpParam: Lpvoid,
    ) -> Hwnd;
    fn DefWindowProcW(hWnd: Hwnd, Msg: u32, wParam: usize, lParam: isize) -> isize;
    fn DestroyWindow(hWnd: Hwnd) -> Bool;
    fn RegisterClassW(lpWndClass: *const WndClassW) -> u16;
    fn GetForegroundWindow() -> *mut c_void;
    fn GetWindowThreadProcessId(window: *mut c_void, process: *mut u32) -> u32;
    fn GetAsyncKeyState(vKey: i32) -> i16;
}

static INIT_STARTED: AtomicBool = AtomicBool::new(false);
static PRESENT_INSTALLED: AtomicBool = AtomicBool::new(false);
static PRESENT_FRAMES: AtomicU64 = AtomicU64::new(0);
static ACCESSIBILITY_LAST_SPEECH_FRAME: AtomicU64 = AtomicU64::new(0);
static ORIGINAL_PRESENT: AtomicUsize = AtomicUsize::new(0);
static TEXT_WIDGET_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static PENDING_TEXT_QUEUE_SPEECH: OnceLock<Mutex<Option<PendingAutoSpeech>>> = OnceLock::new();
static MENU_SELECTED_ROW_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static MENU_CONTROL_INTERACTION_FRAME: AtomicU64 = AtomicU64::new(0);
static MENU_CONTROL_NAVIGATION_FRAME: AtomicU64 = AtomicU64::new(0);
static MENU_CONTROL_INTERACTION_GENERATION: AtomicU64 = AtomicU64::new(0);
static MAIN_MENU_PTR: AtomicUsize = AtomicUsize::new(0);
static MAIN_MENU_CURRENT_SELECTED: AtomicUsize = AtomicUsize::new(usize::MAX);
static MAIN_MENU_STATE_DISPATCH_ROOT: AtomicUsize = AtomicUsize::new(0);
static MAIN_MENU_STATE_DISPATCH_LAST_FRAME: AtomicU64 = AtomicU64::new(0);
static MAIN_MENU_STATE_DISPATCH_STATE: AtomicI32 = AtomicI32::new(i32::MIN);
static SYSTEM_MENU_PTR: AtomicUsize = AtomicUsize::new(0);
static INPUT_KEY_DOWN_MASK: AtomicU64 = AtomicU64::new(0);
static TITLE_MENU_PTR: AtomicUsize = AtomicUsize::new(0);
static DIALOGUE_SCAN_RUNNING: AtomicBool = AtomicBool::new(false);
static DIALOGUE_LAST_SPOKEN_HASH: AtomicU64 = AtomicU64::new(0);
static DIALOGUE_ACTIVE_SLOT_ADDRESS: AtomicUsize = AtomicUsize::new(0);
static LAST_SPEECH_WAS_VOICED_DIALOGUE: AtomicBool = AtomicBool::new(false);
static HUB_ACTIVATE_LAST_EVENT_ID: AtomicI32 = AtomicI32::new(i32::MIN);
static HUB_ACTIVATE_LAST_FRAME: AtomicU64 = AtomicU64::new(0);
static HUB_INTERACTABLE_LAST_EXPLICIT_FRAME: AtomicU64 = AtomicU64::new(0);
static SHOP_UI_ROOT: AtomicUsize = AtomicUsize::new(0);
static INNOCENT_SHOP_UI_ROOT: AtomicUsize = AtomicUsize::new(0);
static SKILL_SHOP_UI_ROOT: AtomicUsize = AtomicUsize::new(0);
static STRATEGY_ASSEMBLY_UI_ROOT: AtomicUsize = AtomicUsize::new(0);
static STRATEGY_ASSEMBLY_LAST_FRAME: AtomicU64 = AtomicU64::new(0);
static STRATEGY_ASSEMBLY_STATE: AtomicI32 = AtomicI32::new(i32::MIN);
static STRATEGY_ASSEMBLY_CHARACTER_CONFIRM_FRAME: AtomicU64 = AtomicU64::new(0);
static STRATEGY_ASSEMBLY_PICKER_INVALIDATION_FRAME: AtomicU64 = AtomicU64::new(0);
static STRATEGY_ASSEMBLY_FALLBACK_VISIBLE: AtomicBool = AtomicBool::new(false);
static LAST_WIDE_MENU_CONTROL: AtomicUsize = AtomicUsize::new(0);
static LAST_WIDE_MENU_CONTROL_FRAME: AtomicU64 = AtomicU64::new(0);
static CHEAT_SHOP_UI_ROOT: AtomicUsize = AtomicUsize::new(0);
static CHEAT_SHOP_LAST_FRAME: AtomicU64 = AtomicU64::new(0);
static SQUAD_SHOP_UI_ROOT: AtomicUsize = AtomicUsize::new(0);
static SQUAD_SHOP_LAST_FRAME: AtomicU64 = AtomicU64::new(0);
static RECRUITER_UI_ROOT: AtomicUsize = AtomicUsize::new(0);
static HOSPITAL_UI_ROOT: AtomicUsize = AtomicUsize::new(0);
static QUEST_UI_ROOT: AtomicUsize = AtomicUsize::new(0);
static SETTINGS_UPDATE_ROOT: AtomicUsize = AtomicUsize::new(0);
static SETTINGS_UPDATE_LAST_FRAME: AtomicU64 = AtomicU64::new(0);
static SETTINGS_UPDATE_STATE: AtomicI32 = AtomicI32::new(i32::MIN);
static FACILITY_UI_KIND: AtomicUsize = AtomicUsize::new(FACILITY_NONE);
static FACILITY_UI_CONTEXT_START_FRAME: AtomicU64 = AtomicU64::new(0);
static SESSION_LOG: OnceLock<Mutex<SessionLog>> = OnceLock::new();
static BATTLE_CURSOR_UPDATE_INSTALLED: AtomicBool = AtomicBool::new(false);
static BATTLE_CURSOR_UPDATE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static BATTLE_CURSOR_ROOT: AtomicUsize = AtomicUsize::new(0);
static BATTLE_SKILL_CONTROLLER: AtomicUsize = AtomicUsize::new(0);
static BATTLE_SKILL_DISPATCH_FRAME: AtomicU64 = AtomicU64::new(0);
static BATTLE_BONUS_TABLE_PROBE_HASH: AtomicU64 = AtomicU64::new(0);
static BATTLE_BONUS_PROGRESS_PROBE_HASH: AtomicU64 = AtomicU64::new(0);
static BATTLE_QUERY_SELECTED_SLOT: AtomicUsize = AtomicUsize::new(usize::MAX);
static BATTLE_MAIN_MENU_SPEECH_LAST: OnceLock<Mutex<Option<BattleMainMenuSpeechSnapshot>>> =
    OnceLock::new();
static BATTLE_CURSOR_SPEECH_STATE: OnceLock<Mutex<BattleCursorSpeechState>> = OnceLock::new();
static BATTLE_DEPLOY_UPDATE_TRAMPOLINE: AtomicUsize = AtomicUsize::new(0);
static BATTLE_DEPLOY_CONTROLLER: AtomicUsize = AtomicUsize::new(0);
static BATTLE_UI_TRACE_UNTIL_FRAME: AtomicU64 = AtomicU64::new(0);
static BATTLE_DRAW_TEXT_SEEN: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
#[derive(Clone)]
struct TextAssignEvent {
    frame: u64,
    call: u64,
    destination: usize,
    source: usize,
    text: String,
}

struct SubtitleSpeechState {
    enabled: bool,
    toggle_key_down: bool,
    pending: Option<(String, bool)>,
}

impl SubtitleSpeechState {
    fn new() -> Self {
        Self {
            enabled: true,
            toggle_key_down: false,
            pending: None,
        }
    }

    fn poll_toggle(&mut self, key_state: u16) -> Option<&'static str> {
        let down = key_state & 0x8000 != 0;
        let pressed = !self.toggle_key_down && (down || key_state & 1 != 0);
        self.toggle_key_down = down;
        if !pressed {
            return None;
        }
        self.enabled = !self.enabled;
        // Toggling must never discard an unvoiced line waiting to be read.
        if self.pending.as_ref().is_some_and(|(_, voiced)| *voiced) {
            self.pending = None;
        }
        Some(if self.enabled {
            "Voiced subtitle narration on. Unvoiced dialogue is always read."
        } else {
            "Voiced subtitle narration off. Unvoiced dialogue is always read."
        })
    }

    fn take(&mut self) -> Option<(String, bool, bool)> {
        // Consume muted lines too: the dialogue readers keep tracking their
        // generations, and cross-source deduplication must still advance.
        self.pending
            .take()
            .map(|(message, voiced)| (message, self.enabled || !voiced, voiced))
    }
}

struct ActiveDialogueState {
    address: usize,
    rows: [String; 3],
    baseline_rows: [String; 3],
    last_raw_rows: [String; 3],
    generation: u64,
    last_change_frame: u64,
    announced_generation: u64,
    last_announced_hash: u64,
    last_announced_message: String,
    script_candidate_hash: u64,
    script_candidate_first_frame: u64,
}

impl ActiveDialogueState {
    fn empty() -> Self {
        Self {
            address: 0,
            rows: std::array::from_fn(|_| String::new()),
            baseline_rows: std::array::from_fn(|_| String::new()),
            last_raw_rows: std::array::from_fn(|_| String::new()),
            generation: 0,
            last_change_frame: 0,
            announced_generation: 0,
            last_announced_hash: 0,
            last_announced_message: String::new(),
            script_candidate_hash: 0,
            script_candidate_first_frame: 0,
        }
    }
}

#[derive(Clone)]
struct RenderedTextLine {
    frame: u64,
    call: u64,
    source: usize,
    text: String,
}

#[derive(Clone)]
struct PendingAutoSpeechMessage {
    source: NoticeSpeechSource,
    frame: u64,
    text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoticeSpeechSource {
    MaterializedRows,
    NoticeObject,
    NotificationEntry,
    StringIdTrace,
    BattleBonusList,
}

impl NoticeSpeechSource {
    fn label(self) -> &'static str {
        match self {
            Self::MaterializedRows => "materialized_rows",
            Self::NoticeObject => "notice_object",
            Self::NotificationEntry => "notification_entry",
            Self::StringIdTrace => "string_id_trace",
            Self::BattleBonusList => "battle_bonus_list",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BattleBonusAwardKind {
    Item,
    Hl(i32),
    Exp(i32),
    ItemLevel(i32),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BattleBonusScreenSpeechState {
    generation: u64,
    controller: usize,
    candidate_hash: u64,
    candidate_frame: u64,
    has_candidate: bool,
    spoken: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BattleBonusCaptureStamp {
    controller: usize,
    frame: u64,
    message_hash: u64,
}

#[derive(Clone)]
struct PendingAutoSpeech {
    messages: Vec<PendingAutoSpeechMessage>,
    started_at: Instant,
    updated_at: Instant,
}

#[derive(Clone, Copy)]
struct NoticeTextLayout {
    row_base: usize,
    row_stride: usize,
    count_offset: usize,
    max_rows: usize,
    snapshot_len: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SkillLearnEvent {
    frame: u64,
    learner: String,
    skill: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HubPositionProfilePhase {
    AwaitingFirstMovement,
    FirstMovement,
    CapturingFirstEndpoint,
    AwaitingSecondMovement,
    SecondMovement,
    FinalIdle,
    Complete,
}

#[derive(Clone)]
struct HubTrackedScalar {
    encoding: HubPositionScalarEncoding,
    address: usize,
    value: f32,
    first_net: f32,
    first_abs: f32,
    idle_before_abs: f32,
    second_net: f32,
    second_abs: f32,
    idle_after_abs: f32,
    invalid_samples: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum HubPositionScalarEncoding {
    Float32,
    Int32,
}

impl HubPositionScalarEncoding {
    fn label(self) -> &'static str {
        match self {
            Self::Float32 => "f32",
            Self::Int32 => "i32",
        }
    }
}

#[repr(C)]
#[derive(Default)]
struct SystemTime {
    year: u16,
    month: u16,
    day_of_week: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}

#[no_mangle]
pub extern "system" fn DllMain(module: Hmodule, reason: Dword, _reserved: Lpvoid) -> Bool {
    if reason == DLL_PROCESS_ATTACH {
        unsafe {
            DisableThreadLibraryCalls(module);
        }
    }
    1
}

#[no_mangle]
pub extern "system" fn D5AccessibilityInit(_loader_module: Hmodule) {
    if INIT_STARTED.swap(true, Ordering::SeqCst) {
        log_line("D5AccessibilityInit ignored; runtime already started");
        return;
    }

    log_line("D5AccessibilityInit called");
    if !game_build_is_supported() {
        // Speech still starts so the player hears why nothing else speaks.
        speech::start("AccessDood is off. It does not support this version of Disgaea 5.");
        return;
    }
    speech::start(concat!(
        "AccessDood ",
        env!("CARGO_PKG_VERSION"),
        " is ready."
    ));
    start_loading();
    unsafe {
        let thread = CreateThread(
            ptr::null_mut(),
            0,
            runtime_thread,
            ptr::null_mut(),
            0,
            ptr::null_mut(),
        );
        if thread.is_null() {
            log_line("ERROR: failed to create runtime thread");
        } else {
            CloseHandle(thread);
            log_line("runtime thread created");
        }
    }
    log_line("payload proof-of-load complete");
}

fn game_build_is_supported() -> bool {
    let build = module_base().ok().and_then(|base| {
        let header =
            unsafe { std::slice::from_raw_parts(base as *const u8, game_build::HEADER_LEN) };
        game_build::identify(header)
    });
    let supported = build == Some(game_build::SUPPORTED_BUILD);
    log_line(&format!(
        "game build supported={} found={:X?} expected={:X?}",
        supported,
        build,
        game_build::SUPPORTED_BUILD
    ));
    supported
}

unsafe extern "system" fn runtime_thread(_param: *mut c_void) -> Dword {
    log_line("runtime thread started");
    Sleep(1500);

    for attempt in 1..=10 {
        match install_present_hook() {
            Ok(()) => {
                log_line(&format!("Present hook installed on attempt {}", attempt));
                match install_text_widget_hook() {
                    Ok(()) => log_line("Text widget hook installed"),
                    Err(err) => log_line(&format!("Text widget hook install failed: {}", err)),
                }
                match install_text_assign_hook() {
                    Ok(()) => log_line("Text assignment hook installed"),
                    Err(err) => log_line(&format!("Text assignment hook install failed: {}", err)),
                }
                match install_draw_text_hook() {
                    Ok(()) => log_line("Draw text hook installed"),
                    Err(err) => log_line(&format!("Draw text hook install failed: {}", err)),
                }
                match install_text_queue_hook() {
                    Ok(()) => log_line("Text queue hook installed"),
                    Err(err) => log_line(&format!("Text queue hook install failed: {}", err)),
                }
                match install_notification_entry_constructor_hook() {
                    Ok(()) => log_line("Notification entry constructor hook installed"),
                    Err(err) => log_line(&format!(
                        "Notification entry constructor hook install failed: {}",
                        err
                    )),
                }
                match install_notice_enqueue_hook() {
                    Ok(()) => log_line("Notice enqueue hook installed"),
                    Err(err) => log_line(&format!("Notice enqueue hook install failed: {}", err)),
                }
                match install_skill_learn_builder_hook() {
                    Ok(()) => log_line("Skill learn event hook installed"),
                    Err(err) => {
                        log_line(&format!("Skill learn event hook install failed: {}", err))
                    }
                }
                match install_string_bridge_hook() {
                    Ok(()) => log_line("String bridge hook installed"),
                    Err(err) => log_line(&format!("String bridge hook install failed: {}", err)),
                }
                match install_string_id_select_hook() {
                    Ok(()) => log_line("String ID selector hook installed"),
                    Err(err) => {
                        log_line(&format!("String ID selector hook install failed: {}", err))
                    }
                }
                match install_menu_add_hook() {
                    Ok(()) => log_line("Menu add hook installed"),
                    Err(err) => log_line(&format!("Menu add hook install failed: {}", err)),
                }
                match install_menu_selected_setter_hook() {
                    Ok(()) => log_line("Menu selected setter hook installed"),
                    Err(err) => log_line(&format!(
                        "Menu selected setter hook install failed: {}",
                        err
                    )),
                }
                match install_menu_control_update_hook() {
                    Ok(()) => log_line("Menu controller update hook installed"),
                    Err(err) => log_line(&format!(
                        "Menu controller update hook install failed: {}",
                        err
                    )),
                }
                match install_menu_selected_row_hook() {
                    Ok(()) => log_line("Menu compact selected-row hook installed"),
                    Err(err) => log_line(&format!(
                        "Menu compact selected-row hook install failed: {}",
                        err
                    )),
                }
                match install_menu_selected_wide_row_hook() {
                    Ok(()) => log_line("Menu wide selected-row hook installed"),
                    Err(err) => log_line(&format!(
                        "Menu wide selected-row hook install failed: {}",
                        err
                    )),
                }
                match install_menu_row_group_select_hook() {
                    Ok(()) => log_line("Menu row-group selector hook installed"),
                    Err(err) => log_line(&format!(
                        "Menu row-group selector hook install failed: {}",
                        err
                    )),
                }
                match install_main_menu_help_hook() {
                    Ok(()) => log_line("Main menu help hook installed"),
                    Err(err) => log_line(&format!("Main menu help hook install failed: {}", err)),
                }
                match install_system_menu_build_hook() {
                    Ok(()) => log_line("System menu build hook installed"),
                    Err(err) => {
                        log_line(&format!("System menu build hook install failed: {}", err))
                    }
                }
                match install_main_menu_state_dispatch_hook() {
                    Ok(()) => log_line("Main Menu ownership hook installed"),
                    Err(err) => {
                        log_line(&format!("Main Menu ownership hook install failed: {}", err))
                    }
                }
                match install_dimension_guide_destination_update_hook() {
                    Ok(()) => log_line("Dimension Guide destination update hook installed"),
                    Err(err) => log_line(&format!(
                        "Dimension Guide destination update hook install failed: {}",
                        err
                    )),
                }
                match install_dimension_guide_stage_update_hook() {
                    Ok(()) => log_line("Dimension Guide stage update hook installed"),
                    Err(err) => log_line(&format!(
                        "Dimension Guide stage update hook install failed: {}",
                        err
                    )),
                }
                match install_hub_activate_hook() {
                    Ok(()) => log_line("Hub activation hook installed"),
                    Err(err) => log_line(&format!("Hub activation hook install failed: {}", err)),
                }
                match install_hub_free_walk_hook() {
                    Ok(()) => log_line("Hub free-walk hook installed"),
                    Err(err) => log_line(&format!("Hub free-walk hook install failed: {}", err)),
                }
                match install_hub_touch_hook() {
                    Ok(()) => log_line("Hub touch hook installed"),
                    Err(err) => log_line(&format!("Hub touch hook install failed: {}", err)),
                }
                match install_shop_ui_build_hook() {
                    Ok(()) => log_line("Shop UI build hook installed"),
                    Err(err) => log_line(&format!("Shop UI build hook install failed: {}", err)),
                }
                match install_innocent_shop_ui_build_hook() {
                    Ok(()) => log_line("Innocent Shop UI build hook installed"),
                    Err(err) => log_line(&format!(
                        "Innocent Shop UI build hook install failed: {}",
                        err
                    )),
                }
                match install_skill_shop_ui_build_hook() {
                    Ok(()) => log_line("Skill Shop UI build hook installed"),
                    Err(err) => {
                        log_line(&format!("Skill Shop UI build hook install failed: {}", err))
                    }
                }
                match install_strategy_assembly_bill_render_hook() {
                    Ok(()) => log_line("Strategy Assembly Topic List renderer hook installed"),
                    Err(err) => log_line(&format!(
                        "Strategy Assembly Topic List renderer hook install failed: {}",
                        err
                    )),
                }
                match install_strategy_assembly_senator_render_hook() {
                    Ok(()) => log_line("Strategy Assembly Senator List renderer hook installed"),
                    Err(err) => log_line(&format!(
                        "Strategy Assembly Senator List renderer hook install failed: {}",
                        err
                    )),
                }
                match install_cheat_shop_adjust_render_hook() {
                    Ok(()) => log_line("Cheat Shop adjustment hook installed"),
                    Err(err) => log_line(&format!(
                        "Cheat Shop adjustment hook install failed: {}",
                        err
                    )),
                }
                match install_squad_shop_state_dispatch_hook() {
                    Ok(()) => log_line("Squad Shop ownership hook installed"),
                    Err(err) => log_line(&format!(
                        "Squad Shop ownership hook install failed: {}",
                        err
                    )),
                }
                match install_recruiter_ui_help_hook() {
                    Ok(()) => log_line("Recruiter UI help hook installed"),
                    Err(err) => {
                        log_line(&format!("Recruiter UI help hook install failed: {}", err))
                    }
                }
                match install_hospital_ui_build_hook() {
                    Ok(()) => log_line("Hospital UI build hook installed"),
                    Err(err) => {
                        log_line(&format!("Hospital UI build hook install failed: {}", err))
                    }
                }
                match install_quest_ui_build_hook() {
                    Ok(()) => log_line("Quest UI build hook installed"),
                    Err(err) => log_line(&format!("Quest UI build hook install failed: {}", err)),
                }
                match install_settings_page_build_hook() {
                    Ok(()) => log_line("Settings page build hook installed"),
                    Err(err) => {
                        log_line(&format!("Settings page build hook install failed: {}", err))
                    }
                }
                match install_characters_screen_render_hook() {
                    Ok(()) => log_line("Characters popup screen hook installed"),
                    Err(err) => log_line(&format!(
                        "Characters popup screen hook install failed: {}",
                        err
                    )),
                }
                match install_settings_update_hook() {
                    Ok(()) => log_line("Settings ownership hook installed"),
                    Err(err) => {
                        log_line(&format!("Settings ownership hook install failed: {}", err))
                    }
                }
                match install_items_screen_initialize_hook() {
                    Ok(()) => log_line("Items command screen hook installed"),
                    Err(err) => log_line(&format!(
                        "Items command screen hook install failed: {}",
                        err
                    )),
                }
                match install_status_page_update_hook() {
                    Ok(()) => log_line("Detailed character status screen hook installed"),
                    Err(err) => log_line(&format!(
                        "Detailed character status screen hook install failed: {}",
                        err
                    )),
                }
                match install_battle_cursor_update_hook() {
                    Ok(()) => log_line("Battle cursor update hook installed"),
                    Err(err) => log_line(&format!(
                        "Battle cursor update hook install failed: {}",
                        err
                    )),
                }
                match install_battle_skill_dispatch_hook() {
                    Ok(()) => log_line("Battle skill dispatcher hook installed"),
                    Err(err) => log_line(&format!(
                        "Battle skill dispatcher hook install failed: {}",
                        err
                    )),
                }
                match install_battle_bonus_screen_init_hook() {
                    Ok(()) => log_line("Battle Bonus List screen hook installed"),
                    Err(err) => log_line(&format!(
                        "Battle Bonus List screen hook install failed: {}",
                        err
                    )),
                }
                match install_battle_bonus_commit_hook() {
                    Ok(()) => log_line("Battle Bonus List award hook installed"),
                    Err(err) => log_line(&format!(
                        "Battle Bonus List award hook install failed: {}",
                        err
                    )),
                }
                match install_battle_deploy_update_hook() {
                    Ok(()) => log_line("Battle deploy update hook installed"),
                    Err(err) => log_line(&format!(
                        "Battle deploy update hook install failed: {}",
                        err
                    )),
                }
                match install_battle_forecast_build_hook() {
                    Ok(()) => log_line("Battle action forecast hook installed"),
                    Err(err) => log_line(&format!(
                        "Battle action forecast hook install failed: {}",
                        err
                    )),
                }
                match install_battle_target_cycle_hooks() {
                    Ok(()) => log_line("Battle unit cycle hooks installed"),
                    Err(err) => {
                        log_line(&format!("Battle unit cycle hook install failed: {}", err))
                    }
                }
                match install_battle_apply_result_hook() {
                    Ok(()) => log_line("Battle result hook installed"),
                    Err(err) => log_line(&format!("Battle result hook install failed: {}", err)),
                }
                start_focus_watch();
                match install_skill_show_hook() {
                    Ok(()) => log_line("Skill description hook installed."),
                    Err(error) => log_line(&format!("Skill description hook failed: {error}")),
                }
                log_line("Title build hook disabled; previous diagnostic run crashed before title menu construction");
                return 0;
            }
            Err(err) => {
                log_line(&format!("Present hook attempt {} failed: {}", attempt, err));
                Sleep(1000);
            }
        }
    }

    log_line("ERROR: Present hook not installed after retries");
    0
}

fn install_present_hook() -> Result<(), String> {
    if PRESENT_INSTALLED.load(Ordering::SeqCst) {
        return Ok(());
    }

    unsafe {
        let hwnd = create_dummy_window()?;
        let result = create_dummy_swapchain(hwnd);
        DestroyWindow(hwnd);

        let swapchain = result?;
        let vtbl = *(swapchain as *mut *mut *mut c_void);
        if vtbl.is_null() {
            com_release(swapchain);
            return Err("swapchain vtable was null".to_string());
        }

        let present_slot = vtbl.add(8);
        let original = *present_slot;
        if original.is_null() {
            com_release(swapchain);
            return Err("Present vtable slot was null".to_string());
        }

        ORIGINAL_PRESENT.store(original as usize, Ordering::SeqCst);
        patch_pointer(present_slot, hooked_present as *mut c_void)?;
        PRESENT_INSTALLED.store(true, Ordering::SeqCst);
        log_line(&format!(
            "IDXGISwapChain::Present vtable patched: original={:p}, hook={:p}",
            original, hooked_present as *const c_void
        ));

        let present: PresentFn = std::mem::transmute(*present_slot);
        let smoke_hr = present(swapchain, 0, 0);
        log_line(&format!(
            "dummy Present smoke test returned hr=0x{:08X}",
            smoke_hr as u32
        ));

        com_release(swapchain);
        Ok(())
    }
}

unsafe fn create_dummy_window() -> Result<Hwnd, String> {
    let class_name = wide_null_str("D5AccessibilityDummyWindow");
    let hinstance = GetModuleHandleW(ptr::null());
    let wc = WndClassW {
        style: 0,
        lpfnWndProc: Some(dummy_wnd_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: hinstance,
        hIcon: ptr::null_mut(),
        hCursor: ptr::null_mut(),
        hbrBackground: ptr::null_mut(),
        lpszMenuName: ptr::null(),
        lpszClassName: class_name.as_ptr(),
    };
    RegisterClassW(&wc);

    let hwnd = CreateWindowExW(
        0,
        class_name.as_ptr(),
        class_name.as_ptr(),
        WS_OVERLAPPEDWINDOW,
        0,
        0,
        64,
        64,
        ptr::null_mut(),
        ptr::null_mut(),
        hinstance,
        ptr::null_mut(),
    );

    if hwnd.is_null() {
        Err("CreateWindowExW failed".to_string())
    } else {
        Ok(hwnd)
    }
}

unsafe extern "system" fn dummy_wnd_proc(
    hwnd: Hwnd,
    msg: u32,
    wparam: usize,
    lparam: isize,
) -> isize {
    match msg {
        WM_DESTROY => 0,
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn create_dummy_swapchain(hwnd: Hwnd) -> Result<*mut c_void, String> {
    let Some(d3d11) =
        load_library(&module_dir().join("d3d11.dll")).or_else(|| load_system_library("d3d11.dll"))
    else {
        return Err("LoadLibraryW failed for d3d11.dll".to_string());
    };
    let Some(create_device_and_swapchain) =
        get_proc::<D3D11CreateDeviceAndSwapChainFn>(d3d11, "D3D11CreateDeviceAndSwapChain")
    else {
        return Err("D3D11CreateDeviceAndSwapChain export missing".to_string());
    };

    let desc = DxgiSwapChainDesc {
        BufferDesc: DxgiModeDesc {
            Width: 64,
            Height: 64,
            RefreshRate: DxgiRational {
                Numerator: 60,
                Denominator: 1,
            },
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            ScanlineOrdering: 0,
            Scaling: 0,
        },
        SampleDesc: DxgiSampleDesc {
            Count: 1,
            Quality: 0,
        },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 1,
        OutputWindow: hwnd,
        Windowed: 1,
        SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
        Flags: 0,
    };

    let mut swapchain: *mut c_void = ptr::null_mut();
    let mut device: *mut c_void = ptr::null_mut();
    let mut feature_level: u32 = 0;
    let mut context: *mut c_void = ptr::null_mut();

    let hr = create_device_and_swapchain(
        ptr::null_mut(),
        D3D_DRIVER_TYPE_HARDWARE,
        ptr::null_mut(),
        0,
        ptr::null(),
        0,
        D3D11_SDK_VERSION,
        &desc,
        &mut swapchain,
        &mut device,
        &mut feature_level,
        &mut context,
    );

    if !context.is_null() {
        com_release(context);
    }
    if !device.is_null() {
        com_release(device);
    }

    if hr != S_OK || swapchain.is_null() {
        Err(format!(
            "D3D11CreateDeviceAndSwapChain failed hr=0x{:08X}, swapchain={:p}",
            hr as u32, swapchain
        ))
    } else {
        log_line(&format!(
            "dummy D3D11 swapchain created, feature_level=0x{:X}, swapchain={:p}",
            feature_level, swapchain
        ));
        Ok(swapchain)
    }
}

unsafe fn patch_pointer(slot: *mut *mut c_void, value: *mut c_void) -> Result<(), String> {
    let mut old_protect: Dword = 0;
    if VirtualProtect(
        slot as *mut c_void,
        std::mem::size_of::<usize>(),
        PAGE_EXECUTE_READWRITE,
        &mut old_protect,
    ) == 0
    {
        return Err("VirtualProtect enable-write failed".to_string());
    }

    ptr::write(slot, value);

    let mut ignored: Dword = 0;
    if VirtualProtect(
        slot as *mut c_void,
        std::mem::size_of::<usize>(),
        old_protect,
        &mut ignored,
    ) == 0
    {
        return Err("VirtualProtect restore failed".to_string());
    }

    Ok(())
}

unsafe fn recent_wide_mana_query_selection(base: usize, frame: u64) -> Option<ManaQuerySelection> {
    let (control, selected, row) = {
        let menus = menu_registry().lock().ok()?;
        menus
            .iter()
            .filter(|cache| {
                cache.last_access_source == MenuControlAccessSource::SelectedWideRow
                    && cache.last_access_frame != 0
                    && frame.saturating_sub(cache.last_access_frame)
                        <= CURRENT_MANA_WIDE_ROW_MAX_AGE_FRAMES
            })
            .max_by_key(|cache| (cache.last_access_frame, cache.last_access_call))
            .map(|cache| (cache.menu, cache.last_selected, cache.last_access_row))?
    };
    let count = read_i32(control.checked_add(0x0C)?)?;
    if count <= 0
        || count > i32::from(CHARACTER_RECORD_MAX_COUNT)
        || selected < 0
        || selected >= count
        || read_i32(control.checked_add(MENU_SELECTED_FIELD_OFFSET)?) != Some(selected)
    {
        return None;
    }
    let character = wide_menu_row_character(base, row)?;
    Some(ManaQuerySelection {
        character,
        name: status_page_character_name(character)?,
        source: "wide_character_row",
    })
}

unsafe fn current_mana_query_selection(frame: u64) -> Option<ManaQuerySelection> {
    if let Some(root) = active_status_page_root(frame) {
        let character = read_usize(root.checked_add(STATUS_PAGE_CHARACTER_POINTER_OFFSET)?)?;
        return Some(ManaQuerySelection {
            character,
            name: status_page_character_name(character)?,
            source: "status",
        });
    }
    if let Some(root) = active_evility_management_root() {
        let character = read_usize(root.checked_add(EVILITY_MANAGEMENT_CHARACTER_POINTER_OFFSET)?)?;
        return Some(ManaQuerySelection {
            character,
            name: status_page_character_name(character)?,
            source: "evility_management",
        });
    }

    let base = module_base().ok()?;
    if build_strategy_assembly_speech_snapshot(base).is_some() {
        let root = STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst);
        let character = strategy_assembly_selected_character(root)?;
        return Some(ManaQuerySelection {
            character,
            name: status_page_character_name(character)?,
            source: "strategy_assembly",
        });
    }
    if let Some(snapshot) = build_skill_shop_speech_snapshot(base) {
        return Some(ManaQuerySelection {
            character: snapshot.character,
            name: snapshot.character_name,
            source: "skill_shop",
        });
    }
    if let Some(snapshot) = build_squad_shop_speech_snapshot(base) {
        if let (Some(character), Some(name)) = (snapshot.character, snapshot.character_name) {
            return Some(ManaQuerySelection {
                character,
                name,
                source: "squad_shop",
            });
        }
    }
    if let Some(selection) = hospital_treatment_selection(base) {
        return Some(ManaQuerySelection {
            character: selection.character,
            name: status_page_character_name(selection.character)?,
            source: "hospital",
        });
    }
    if let Some(selection) = recent_wide_mana_query_selection(base, frame) {
        return Some(selection);
    }
    let snapshot = current_battle_query_snapshot()?;
    let (_, unit) = selected_battle_query_unit(&snapshot)?;
    if unit.character < 0x10000 {
        return None;
    }
    let (name, _) = battle_unit_identity(snapshot.root, unit);
    Some(ManaQuerySelection {
        character: unit.character,
        name,
        source: "battle",
    })
}

unsafe fn announce_current_hl(frame: u64) {
    let value = module_base().ok().and_then(|base| read_current_hl(base));
    let message = value
        .map(|hl| format!("Current HL: {}.", hl))
        .unwrap_or_else(|| "Current HL is unavailable.".to_string());
    let spoken = speak(&message, true);
    log_line(&format!(
        "F4 HL query frame={} value={:?} speech={} message={:?}",
        frame, value, spoken, message
    ));
}

unsafe fn announce_current_mana(frame: u64) {
    let selection = current_mana_query_selection(frame);
    let mana = selection
        .as_ref()
        .and_then(|selection| read_character_mana(selection.character));
    let message = match (selection.as_ref(), mana) {
        (Some(selection), Some(mana)) => {
            format!("{} has {} Mana.", selection.name, mana)
        }
        (Some(selection), None) => {
            format!("Mana is unavailable for {}.", selection.name)
        }
        (None, _) => "Mana is character-specific. No character is selected.".to_string(),
    };
    let spoken = speak(&message, true);
    log_line(&format!(
        "F5 Mana query frame={} source={} character=0x{:X} value={:?} speech={} message={:?}",
        frame,
        selection
            .as_ref()
            .map(|selection| selection.source)
            .unwrap_or("none"),
        selection
            .as_ref()
            .map(|selection| selection.character)
            .unwrap_or(0),
        mana,
        spoken,
        message
    ));
}

/// Logs every so often how fast the game runs and how much of that the mod's
/// own work takes.
fn record_frame_time(frame: u64, work_started: Instant) {
    const FRAMES: u32 = 1_800;
    struct Window {
        started: Instant,
        frames: u32,
        work: Duration,
        longest: Duration,
    }
    static WINDOW: Mutex<Option<Window>> = Mutex::new(None);

    let now = Instant::now();
    let work = now.duration_since(work_started);
    let Ok(mut current) = WINDOW.lock() else {
        return;
    };
    let window = current.get_or_insert(Window {
        started: work_started,
        frames: 0,
        work: Duration::ZERO,
        longest: Duration::ZERO,
    });
    window.frames += 1;
    window.work += work;
    window.longest = window.longest.max(work);
    if window.frames < FRAMES {
        return;
    }
    let seconds = now.duration_since(window.started).as_secs_f64().max(0.001);
    log_line(&format!(
        "frame_time frame={} fps={:.1} mod_average_us={} mod_longest_us={}",
        frame,
        f64::from(window.frames) / seconds,
        window.work.as_micros() / u128::from(window.frames),
        window.longest.as_micros()
    ));
    *current = None;
}

unsafe extern "system" fn hooked_present(
    this: *mut c_void,
    sync_interval: u32,
    flags: u32,
) -> Hresult {
    let frame = PRESENT_FRAMES.fetch_add(1, Ordering::SeqCst) + 1;
    let work_started = Instant::now();
    begin_key_frame();
    let f4_pressed = function_key_pressed(VK_F4);
    let f5_pressed = function_key_pressed(VK_F5);
    let subtitle_toggle_message = subtitle_speech_state()
        .lock()
        .ok()
        .and_then(|mut state| state.poll_toggle(key_state(VK_F6)));
    let f12_pressed = function_key_pressed(VK_F12);
    let f12_down = (key_state(VK_F12) & 0x8000) != 0;
    if f5_pressed {
        arm_menu_control_interaction(frame, false);
    }
    let present_record = || {
        format!(
            "Present hook frame={}, this={:p}, sync_interval={}, flags=0x{:X}",
            frame, this, sync_interval, flags
        )
    };
    if frame <= 5 {
        log_line(&present_record());
    } else if frame % 300 == 0 {
        log_verbose(present_record);
    }

    poll_facility_common_help_observation(frame);
    poll_facility_ui_probe(frame);
    poll_shop_speech(frame);
    poll_recruiter_speech(frame);
    poll_record_panel_speech(frame);
    poll_battle_base_panel_location(frame);
    poll_item_world_floor(frame);
    poll_item_world_rest_area(frame);
    poll_battle_main_menu_speech(frame);
    poll_battle_command_speech(frame);
    poll_battle_skill_speech(frame);
    poll_battle_skill_range_type_speech(frame);
    poll_battle_footprint_explorer_lifecycle(frame);
    poll_input_edges(frame, f12_down);
    poll_confirm_prompt(frame);
    poll_hub_walk(frame);
    poll_pending_hub_activation(frame);
    poll_chara_world(frame);
    poll_chara_board(frame);
    poll_screen_text(frame);
    // F12 arms a closed-loop room navigator. It observes movement after the
    // current physical-key snapshot and announces only changed commands,
    // progress, obstacles, or arrival; no visual correction is required.
    poll_strategy_assembly_room_navigation(frame);
    poll_assembly_room(frame);
    poll_strategy_assembly_room_action_speech(frame);
    poll_strategy_assembly_owner(frame);
    poll_battle_target_cycle(frame);
    poll_battle_cursor_speech(frame);
    poll_battle_facing_speech(frame);
    poll_battle_deploy_speech(frame);
    // What an attack looks like comes before what it does.
    poll_skill_show(frame);
    // Queue settled combat results after navigation speech. The
    // interrupt=false path preserves their order without cutting off either
    // the cursor announcement or an earlier hit.
    poll_battle_result_speech_runtime(frame);
    poll_bonus_gauge(frame);
    poll_battle_bonus_screen_speech(frame);
    poll_battle_probe(frame);
    poll_battle_forecast_probe(frame);
    poll_battle_bonus_table_probe(frame);
    poll_battle_bonus_progress_probe(frame);
    poll_active_dialogue_state(frame);
    maybe_start_dialogue_auto_discovery(frame);
    poll_skit_dialogue_state(frame);
    poll_innocent_shop_speech(frame, f5_pressed);
    poll_skill_shop_speech(frame, f5_pressed);
    poll_strategy_assembly_speech(frame, f5_pressed);
    poll_cheat_shop_speech(frame, f5_pressed);
    poll_squad_shop_speech(frame, f5_pressed);
    poll_interrogation_room(frame);
    poll_system_menu(frame);
    poll_dimension_guide_speech(frame);
    poll_characters_popup_speech(frame);
    poll_item_command_speech(frame);
    poll_status_page_speech(frame);
    poll_status_page_detail_hotkeys(frame);
    poll_battle_result_hotkey(frame);
    poll_geo_overview(frame);
    poll_look_keys(frame);
    poll_growth(frame);
    poll_evility_management_speech(frame);
    poll_equipment_speech(frame);
    poll_story_pictures(frame);
    drain_dialogue_speech();
    drain_text_queue_speech();
    drain_main_menu_speech();
    poll_menu_registry(frame, f5_pressed);

    if f4_pressed {
        announce_current_hl(frame);
    }

    if f5_pressed {
        announce_current_mana(frame);
    }

    if verbose_logging() {
        if function_key_pressed(VK_F7) {
            start_dialogue_scan_thread();
        }
        if function_key_pressed(VK_F8) {
            start_memory_scan_thread();
        }
        if function_key_pressed(VK_F9) {
            start_string_trace(frame);
        }
    }

    let f10_pressed = function_key_pressed(VK_F10);
    let f11_pressed = function_key_pressed(VK_F11);
    let footprint_modal = battle_footprint_explorer_suppresses_game_input();
    if f12_pressed && !footprint_modal && STRATEGY_ASSEMBLY_UI_ROOT.load(Ordering::SeqCst) == 0 {
        let _ = recover_strategy_assembly_fallback_owner_for_query(frame);
    }
    let battle_snapshot = if (f11_pressed || f12_pressed) && !footprint_modal {
        current_battle_query_snapshot()
    } else {
        None
    };
    if f11_pressed {
        log_hub_query_ui_state(frame, "F11", battle_snapshot.is_some());
    }
    if f12_pressed {
        log_hub_query_ui_state(frame, "F12", battle_snapshot.is_some());
    }

    if f10_pressed && footprint_modal {
        log_line(&format!(
            "F10 ignored by footprint explorer frame={}",
            frame
        ));
    } else if f10_pressed {
        if !toggle_battle_exploration_mode(frame) {
            let message = "No active battle.";
            let spoken = speak(message, true);
            log_line(&format!(
                "F10 battle exploration toggle unavailable frame={} speech={} message={:?}",
                frame, spoken, message
            ));
        }
    }

    if f11_pressed && footprint_modal {
        log_line(&format!(
            "F11 ignored by footprint explorer frame={}",
            frame
        ));
    } else if f11_pressed {
        let reverse = (key_state(VK_SHIFT) & 0x8000) != 0;
        if let Some(snapshot) = battle_snapshot.as_ref() {
            cycle_battle_query_unit(frame, snapshot, if reverse { -1 } else { 1 });
        } else if let Some(owner) = live_hub_query_ui_owner(frame) {
            let message = owner.blocked_message();
            let spoken = speak(message, true);
            log_line(&format!(
                "F11 hub selection suppressed frame={} owner={} speech={} message={:?}",
                frame,
                owner.label(),
                spoken,
                message
            ));
        } else {
            refresh_hub_interactable_actors(frame, if reverse { -1 } else { 1 }, true);
        }
    }

    if f12_pressed {
        if battle_footprint_explorer_is_active() {
            close_battle_footprint_explorer(frame, None);
        } else if battle_footprint_explorer_release_is_blocked() {
            let message = "Release the footprint explorer controls before reopening it.";
            let spoken = speak(message, true);
            log_line(&format!(
                "F12 footprint explorer release blocked frame={} speech={} message={:?}",
                frame, spoken, message
            ));
        } else if let Some(root) = active_status_page_root(frame) {
            let message = if read_i32(root.saturating_add(STATUS_PAGE_TAB_OFFSET)) == Some(0) {
                "Status screen active. Press F1 for stats, F2 for resistances and aptitudes, or F3 for weapon mastery."
            } else {
                "Status screen active. Its focused page is spoken automatically."
            };
            let spoken = speak(message, true);
            log_line(&format!(
                "F12 suppressed by detailed status screen frame={} speech={}",
                frame, spoken
            ));
        } else if active_evility_management_root().is_some() {
            let message = "Evility screen active. Its focused row is spoken automatically.";
            let spoken = speak(message, true);
            log_line(&format!(
                "F12 suppressed by Evility management screen frame={} speech={}",
                frame, spoken
            ));
        } else if interrogation_room_is_open() {
            if !announce_context_detail(frame) {
                let message = "No more details here.";
                let spoken = speak(message, true);
                log_line(&format!(
                    "F12 interrogation detail unavailable frame={} speech={}",
                    frame, spoken
                ));
            }
        } else if active_equipment_root().is_some() {
            if !announce_context_detail(frame) {
                let message = "No additional item details are available for this selection.";
                let spoken = speak(message, true);
                log_line(&format!(
                    "F12 equipment detail unavailable frame={} speech={} message={:?}",
                    frame, spoken, message
                ));
            }
        } else if active_characters_screen_root(frame).is_some() {
            let message = "Characters screen active.";
            let spoken = speak(message, true);
            log_line(&format!(
                "F12 suppressed by Characters screen frame={} speech={}",
                frame, spoken
            ));
        } else if module_base()
            .ok()
            .is_some_and(|module| battle_item_list_is_active(module))
        {
            if !announce_context_detail(frame) {
                let message = "No additional Battle Item details are available for this selection.";
                let spoken = speak(message, true);
                log_line(&format!(
                    "F12 battle item detail unavailable frame={} speech={} message={:?}",
                    frame, spoken, message
                ));
            }
        } else if module_base()
            .ok()
            .is_some_and(|module| battle_bonus_list_is_selected(module))
        {
            if !announce_context_detail(frame) {
                let message = "Bonus List prize details are unavailable.";
                let spoken = speak(message, true);
                log_line(&format!(
                    "F12 battle Bonus List detail unavailable frame={} speech={}",
                    frame, spoken
                ));
            }
        } else {
            match open_battle_footprint_explorer(frame) {
                BattleFootprintExplorerOpenOutcome::Opened => {}
                BattleFootprintExplorerOpenOutcome::Unavailable(message) => {
                    let spoken = speak(&message, true);
                    log_line(&format!(
                        "F12 footprint explorer unavailable frame={} speech={} message={:?}",
                        frame, spoken, message
                    ));
                }
                BattleFootprintExplorerOpenOutcome::NotApplicable => {
                    if let Some(message) = battle_snapshot
                        .as_ref()
                        .and_then(|snapshot| geo_panel_detail(snapshot))
                    {
                        let spoken = speak(&message, true);
                        log_line(&format!(
                            "F12 geo panel detail frame={frame} speech={spoken} message={message:?}"
                        ));
                    } else if let Some(snapshot) = battle_snapshot.as_ref() {
                        announce_selected_battle_unit(frame, snapshot);
                    } else if module_base()
                        .ok()
                        .is_some_and(|module| items_screen_context_detail(module, frame).is_some())
                    {
                        announce_context_detail(frame);
                    } else if let Some(owner) = live_hub_query_ui_owner(frame) {
                        let message = owner.blocked_message();
                        let spoken = speak(message, true);
                        log_line(&format!(
                            "F12 hub activation suppressed frame={} owner={} speech={} message={:?}",
                            frame,
                            owner.label(),
                            spoken,
                            message
                        ));
                    } else if !announce_context_detail(frame) {
                        activate_selected_hub_interactable(frame);
                    }
                }
            }
        }
    }

    if let Some(message) = subtitle_toggle_message {
        // Announce after the automatic readers so the confirmation is heard.
        // Only interrupt a voiced subtitle, never the sole reading of an
        // unvoiced line (or a menu/notice announcement).
        let interrupt = LAST_SPEECH_WAS_VOICED_DIALOGUE.load(Ordering::SeqCst);
        let spoken = speak(message, interrupt);
        log_line(&format!(
            "F6 subtitle speech toggle frame={} speech={} message={:?}",
            frame, spoken, message
        ));
        let enabled = subtitle_speech_state().lock().map(|state| state.enabled);
        if let Ok(enabled) = enabled {
            if let Err(error) = settings::save_voiced_subtitles(&module_dir(), enabled) {
                log_line(&format!("ERROR: settings were not saved: {error}"));
            }
        }
    }

    record_frame_time(frame, work_started);

    let original = ORIGINAL_PRESENT.load(Ordering::SeqCst);
    if original == 0 {
        return 0x8000_4005u32 as i32;
    }
    let present: PresentFn = std::mem::transmute(original);
    present(this, sync_interval, flags)
}

fn pending_text_queue_speech() -> &'static Mutex<Option<PendingAutoSpeech>> {
    PENDING_TEXT_QUEUE_SPEECH.get_or_init(|| Mutex::new(None))
}

fn is_cross_source_notice_duplicate(
    messages: &[PendingAutoSpeechMessage],
    source: NoticeSpeechSource,
    frame: u64,
    message: &str,
) -> bool {
    messages.iter().rev().any(|queued| {
        queued.source != source && queued.frame.abs_diff(frame) <= 1 && queued.text == message
    })
}

fn queue_text_queue_speech(source: NoticeSpeechSource, message: String) {
    let message = normalize_dialogue_message(&message);
    if !is_speakable_text(&message) {
        return;
    }

    if let Ok(mut pending) = pending_text_queue_speech().lock() {
        let now = Instant::now();
        let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
        if let Some(batch) = pending.as_mut() {
            if is_cross_source_notice_duplicate(&batch.messages, source, frame, &message) {
                log_line(&format!(
                    "notice_duplicate_suppressed source={} frame={} text={:?}",
                    source.label(),
                    frame,
                    message
                ));
                return;
            }
            let new_len = batch
                .messages
                .iter()
                .map(|queued| queued.text.len())
                .sum::<usize>()
                .saturating_add(message.len());
            if batch.messages.len() < NOTICE_SPEECH_MAX_MESSAGES
                && new_len <= NOTICE_SPEECH_MAX_BATCH_BYTES
            {
                batch.messages.push(PendingAutoSpeechMessage {
                    source,
                    frame,
                    text: message,
                });
                batch.updated_at = now;
            } else {
                log_line(
                    "notice speech batch reached its safety limit; preserving the queued batch",
                );
            }
        } else {
            *pending = Some(PendingAutoSpeech {
                messages: vec![PendingAutoSpeechMessage {
                    source,
                    frame,
                    text: message,
                }],
                started_at: now,
                updated_at: now,
            });
        }
    }
}

#[derive(Clone)]
struct HubPositionSample {
    address: usize,
    values: [f32; 3],
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HubInteractableActor {
    slot: usize,
    address: usize,
    event_id: i32,
    character_id: i32,
    destination_index: usize,
    /// For someone who isn't in the hub's list.
    name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StrategyAssemblyRoomActor {
    slot: usize,
    address: usize,
    character: usize,
    character_id: i32,
    name: String,
    class_name: String,
    viewpoint: Option<i16>,
    viewpoint_label: String,
    preference_text: String,
    sleeping: bool,
    drunk: bool,
    speakers_active: bool,
    tile_x: i32,
    tile_y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StrategyAssemblyRoomMovementKey {
    W,
    A,
    S,
    D,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StrategyAssemblyRoomMovementCommand {
    W,
    A,
    S,
    D,
    WAndA,
    WAndD,
    AAndS,
    SAndD,
}

impl StrategyAssemblyRoomMovementCommand {
    fn keys(
        self,
    ) -> (
        StrategyAssemblyRoomMovementKey,
        Option<StrategyAssemblyRoomMovementKey>,
    ) {
        use StrategyAssemblyRoomMovementCommand::*;
        use StrategyAssemblyRoomMovementKey as Key;
        match self {
            W => (Key::W, None),
            A => (Key::A, None),
            S => (Key::S, None),
            D => (Key::D, None),
            WAndA => (Key::W, Some(Key::A)),
            WAndD => (Key::W, Some(Key::D)),
            AAndS => (Key::A, Some(Key::S)),
            SAndD => (Key::S, Some(Key::D)),
        }
    }

    fn log_label(self) -> &'static str {
        match self {
            Self::W => "W",
            Self::A => "A",
            Self::S => "S",
            Self::D => "D",
            Self::WAndA => "W+A",
            Self::WAndD => "W+D",
            Self::AAndS => "A+S",
            Self::SAndD => "S+D",
        }
    }

    fn spoken_label(self) -> &'static str {
        match self {
            Self::W => "W",
            Self::A => "A",
            Self::S => "S",
            Self::D => "D",
            Self::WAndA => "W and A together",
            Self::WAndD => "W and D together",
            Self::AAndS => "A and S together",
            Self::SAndD => "S and D together",
        }
    }

    fn grid_delta(self) -> (i32, i32) {
        match self {
            Self::W => (-1, 1),
            Self::A => (-1, -1),
            Self::S => (1, -1),
            Self::D => (1, 1),
            Self::WAndA => (-1, 0),
            Self::WAndD => (0, 1),
            Self::AAndS => (0, -1),
            Self::SAndD => (1, 0),
        }
    }

    fn vector(self) -> (f32, f32) {
        let delta = self.grid_delta();
        (delta.0 as f32, delta.1 as f32)
    }

    fn from_grid_delta(delta_x: i32, delta_y: i32) -> Option<Self> {
        match (delta_x.signum(), delta_y.signum()) {
            (-1, 1) => Some(Self::W),
            (-1, -1) => Some(Self::A),
            (1, -1) => Some(Self::S),
            (1, 1) => Some(Self::D),
            (-1, 0) => Some(Self::WAndA),
            (0, 1) => Some(Self::WAndD),
            (0, -1) => Some(Self::AAndS),
            (1, 0) => Some(Self::SAndD),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
struct StrategyAssemblyRoomCollisionMap {
    width: usize,
    height: usize,
    cells: Vec<u8>,
}

impl StrategyAssemblyRoomCollisionMap {
    fn contains(&self, tile: (i32, i32)) -> bool {
        tile.0 >= 0
            && tile.1 >= 0
            && (tile.0 as usize) < self.width
            && (tile.1 as usize) < self.height
    }

    fn is_walkable(&self, tile: (i32, i32)) -> bool {
        self.contains(tile)
            && self
                .cells
                .get(tile.0 as usize * BATTLE_GRID_SIDE + tile.1 as usize)
                .is_some_and(|value| *value != 1)
    }
}

#[derive(Debug)]
struct StrategyAssemblyRoomNavigationState {
    slot: usize,
    actor: usize,
    character_id: i32,
    name: String,
    command: StrategyAssemblyRoomMovementCommand,
    next_tile: Option<(i32, i32)>,
    blocked_tiles: HashSet<(i32, i32)>,
    route_available: bool,
    collision_map: Option<StrategyAssemblyRoomCollisionMap>,
    last_world: (f32, f32),
    last_motion_frame: u64,
    key_was_down: bool,
    awaiting_release: bool,
    release_observed_frame: Option<u64>,
    wrong_input_started_frame: Option<u64>,
    waypoint_best_distance_squared: Option<f32>,
    last_waypoint_progress_frame: u64,
    last_command_frame: u64,
    last_progress_frame: u64,
    last_announced_distance: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TownDestination {
    row_index: usize,
    character_id: i32,
    level: i32,
    x: i32,
    y: i32,
    shop_type: i32,
    shop_icon: i32,
    name_en: String,
}

fn speak(text: &str, interrupt: bool) -> bool {
    let queued = speech::queue(text, interrupt);
    if queued {
        remember_speech(text);
        LAST_SPEECH_WAS_VOICED_DIALOGUE.store(false, Ordering::SeqCst);
        ACCESSIBILITY_LAST_SPEECH_FRAME.store(
            PRESENT_FRAMES.load(Ordering::SeqCst).max(1),
            Ordering::SeqCst,
        );
    }
    queued
}

fn load_library(path: &Path) -> Option<Hmodule> {
    let wide = wide_null_path(path);
    let module = unsafe { LoadLibraryW(wide.as_ptr()) };
    if module.is_null() {
        None
    } else {
        Some(module)
    }
}

fn load_system_library(name: &str) -> Option<Hmodule> {
    let wide = wide_null_str(name);
    let module = unsafe { LoadLibraryW(wide.as_ptr()) };
    if module.is_null() {
        None
    } else {
        Some(module)
    }
}

unsafe fn get_proc<T>(module: Hmodule, name: &str) -> Option<T> {
    let cname = CString::new(name).ok()?;
    let proc = GetProcAddress(module, cname.as_ptr());
    if proc.is_null() {
        None
    } else {
        Some(std::mem::transmute_copy(&proc))
    }
}

fn module_dir() -> PathBuf {
    let mut buf = [0u16; MAX_PATH];
    let len = unsafe { GetModuleFileNameW(ptr::null_mut(), buf.as_mut_ptr(), buf.len() as Dword) }
        as usize;
    let exe = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
    exe.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
}

fn session_log() -> &'static Mutex<SessionLog> {
    SESSION_LOG.get_or_init(|| {
        let mut now = SystemTime::default();
        unsafe { GetLocalTime(&mut now) };
        let header = format!(
            "AccessDood {} session started {:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            env!("CARGO_PKG_VERSION"),
            now.year,
            now.month,
            now.day,
            now.hour,
            now.minute,
            now.second
        );
        Mutex::new(SessionLog::start(&module_dir(), header))
    })
}

fn log_line(message: &str) {
    if let Ok(mut log) = session_log().lock() {
        log.line(message);
    }
}

/// Logs high-volume detail only when the tester has opted in with the marker
/// file. The message is not built otherwise.
fn log_verbose(message: impl FnOnce() -> String) {
    if let Ok(mut log) = session_log().lock() {
        if log.verbose {
            log.line(&message());
        }
    }
}

/// Whether the tester has opted in to detailed logging and the diagnostic keys.
fn verbose_logging() -> bool {
    session_log().lock().is_ok_and(|log| log.verbose)
}

fn wide_null_path(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect()
}

fn wide_null_str(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

#[cfg(test)]
mod tests;
