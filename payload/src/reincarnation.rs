//! The reincarnation screen of the Strategy Assembly: class, name, capability,
//! bonus points, element, personality, color and the final question.

use super::*;

const REINCARNATION_PTR_OFFSET: usize = 0x07B5_8E38;
const REINCARNATION_VTABLE_OFFSET: usize = 0x98_BC90;
const REINCARNATION_STEP_OFFSET: usize = 0x14;
const REINCARNATION_RESULT_OFFSET: usize = 0x18;
/// The screen is the Recruiter's editor, which starts here inside the Recruiter.
const RECRUITER_EDITOR_OFFSET: usize = 0x1_09D8;

const CLASS_FAMILY_OFFSET: usize = 0x84;
const CLASS_RANK_OFFSET: usize = 0x88;
const CLASS_FAMILIES_OFFSET: usize = 0x90;
const CLASS_FAMILY_COUNT_OFFSET: usize = 0x208;
const CLASS_FAMILY_MAX: i32 = 47;
const CHARACTER_OFFSET: usize = 0x1_F1A8;
const CAPABILITY_POINTS_OFFSET: usize = 0x1_C7A0;
const CAPABILITY_COST_OFFSET: usize = 0x1_C7A8;
const CAPABILITY_STRIDE: usize = 0x248;
const CAPABILITY_ROW_STRIDE: usize = 0x10;
const CAPABILITY_ROW_BLOCKED_OFFSET: usize = 0x0C;

const STEP_CLASS: i32 = 0;
const STEP_NAME: i32 = 1;
const STEP_CAPABILITY: i32 = 2;
const STEP_STATS: i32 = 3;
const STEP_ELEMENT: i32 = 5;
const STEP_PERSONALITY: i32 = 6;
const STEP_COLOR: i32 = 7;
const STEP_CONFIRM: i32 = 8;
const STEP_COMPLETE: i32 = 9;
const STEP_CLASS_AGAIN: i32 = 10;
const STEP_DISCARD: i32 = 11;
const SETTLE_FRAMES: u64 = 3;

const CONFIRM_STRING_ID: u32 = 0x2A9A;
const COMPLETE_STRING_ID: u32 = 0x2A9B;
const ITEMS_FULL_STRING_ID: u32 = 0x2901;
const DISCARD_STRING_ID: u32 = 0x28FA;

static REINCARNATION: Mutex<Option<Progress>> = Mutex::new(None);

struct Progress {
    screen: usize,
    step: i32,
    step_frame: u64,
    spoken: Option<Row>,
    greeted: bool,
}

#[derive(Clone, PartialEq, Eq)]
struct Row {
    /// Said when the step opens.
    opening: String,
    /// Said when only the choice changed.
    change: String,
    /// List that the general menu reader must leave alone.
    control: usize,
}

impl Row {
    fn labelled(category: &str, value: String, control: usize) -> Self {
        Self {
            opening: format!("{category}, {value}"),
            change: value,
            control,
        }
    }
}

unsafe fn live_screen(base: usize) -> Option<usize> {
    let screen = read_usize(base.checked_add(REINCARNATION_PTR_OFFSET)?)?;
    (screen >= 0x10000
        && read_usize(screen)? == base.checked_add(REINCARNATION_VTABLE_OFFSET)?
        && read_i32(screen.checked_add(REINCARNATION_RESULT_OFFSET)?)? == 0)
        .then_some(screen)
}

pub(crate) fn format_reincarnation_class(
    name: &str,
    rank: i32,
    ranks: i32,
    current: bool,
) -> String {
    let current = if current { " Current class." } else { "" };
    if ranks > 1 {
        format!("{name}, rank {} of {ranks}.{current}", rank + 1)
    } else {
        format!("{name}.{current}")
    }
}

pub(crate) fn format_reincarnation_capability(
    label: &str,
    points: i32,
    cost: i64,
    mana: Option<u32>,
    blocked: bool,
) -> String {
    let kind = if points < 0 { "penalty" } else { "bonus" };
    let unit = if points.abs() == 1 { "point" } else { "points" };
    let mut message = format!("{label}. {} {kind} {unit}. {cost} Mana", points.abs());
    if let Some(mana) = mana {
        message.push_str(&format!(" of {mana}"));
    }
    message.push('.');
    if blocked {
        message.push_str(" Not enough Mana.");
    }
    message
}

/// The class under the cursor, its rank and the number of ranks.
unsafe fn focused_class(screen: usize) -> Option<(i32, i32, i32)> {
    let family = read_i32(screen.checked_add(CLASS_FAMILY_OFFSET)?)?;
    let families = read_i32(screen.checked_add(CLASS_FAMILY_COUNT_OFFSET)?)?;
    if !(1..=CLASS_FAMILY_MAX).contains(&families) || !(0..families).contains(&family) {
        return None;
    }
    let entry = screen.checked_add(CLASS_FAMILIES_OFFSET + family as usize * 8)?;
    let first = read_i32(entry)?;
    let ranks = read_i32(entry.checked_add(4)?)?;
    let rank = read_i32(screen.checked_add(CLASS_RANK_OFFSET)?)?;
    (first > 0 && (1..=10).contains(&ranks) && (0..ranks).contains(&rank)).then_some((
        first + rank,
        rank,
        ranks,
    ))
}

unsafe fn chosen_class(screen: usize, root: usize) -> Option<i32> {
    match read_i32(screen.checked_add(REINCARNATION_STEP_OFFSET)?)? {
        STEP_CLASS | STEP_CLASS_AGAIN => focused_class(screen).map(|(class_id, ..)| class_id),
        _ => read_i32(root.checked_add(RECRUITER_CLASS_ID_OFFSET)?),
    }
}

unsafe fn capability_row(screen: usize, root: usize) -> Option<Row> {
    let (_, selected) = recruiter_list_selection(root, RECRUITER_CAPABILITY_LIST_OFFSET, 6)?;
    let place = usize::try_from(selected).ok()?;
    let points =
        read_i32(screen.checked_add(CAPABILITY_POINTS_OFFSET + place * CAPABILITY_STRIDE)?)?;
    let cost = read_i64(screen.checked_add(CAPABILITY_COST_OFFSET + place * CAPABILITY_STRIDE)?)
        .filter(|cost| *cost >= 0)?;
    let control = root.checked_add(RECRUITER_CAPABILITY_LIST_OFFSET)?;
    let blocked = read_i32(control.checked_add(
        MENU_ENTRY_BASE_OFFSET + place * CAPABILITY_ROW_STRIDE + CAPABILITY_ROW_BLOCKED_OFFSET,
    )?)? != 0;
    let mana = read_usize(screen.checked_add(CHARACTER_OFFSET)?)
        .and_then(|character| read_character_mana(character));
    Some(Row::labelled(
        "Capability",
        format_reincarnation_capability(
            recruiter_capability_label(selected)?,
            points,
            cost,
            mana,
            blocked,
        ),
        control,
    ))
}

unsafe fn confirm_row(base: usize, root: usize) -> Option<Row> {
    let yes = read_u8(root.checked_add(RECRUITER_CONFIRM_YES_OFFSET)?)? == 1;
    let choice = if yes { "Yes." } else { "No." };
    let mut opening = format!("Name, {}.", recruiter_name(root)?);
    if let Some(class) = read_i32(root.checked_add(RECRUITER_CLASS_ID_OFFSET)?)
        .and_then(|class_id| character_master_name(base, class_id, true))
    {
        push_sentence(&mut opening, &format!("Class, {class}"));
    }
    if let Some(capability) = read_i32(root.checked_add(RECRUITER_CAPABILITY_OFFSET)?)
        .and_then(recruiter_capability_label)
    {
        push_sentence(&mut opening, &format!("Capability, {capability}"));
    }
    let question = localized_ui_string_by_id(base, CONFIRM_STRING_ID)
        .unwrap_or_else(|| "Reincarnate?".to_string());
    push_sentence(&mut opening, &question);
    push_sentence(&mut opening, choice);
    Some(Row {
        opening,
        change: choice.to_string(),
        control: 0,
    })
}

unsafe fn step_row(base: usize, screen: usize, step: i32) -> Option<Row> {
    let root = screen.checked_sub(RECRUITER_EDITOR_OFFSET)?;
    match step {
        STEP_CLASS | STEP_CLASS_AGAIN => {
            let (class_id, rank, ranks) = focused_class(screen)?;
            let current = read_usize(screen.checked_add(CHARACTER_OFFSET)?)
                .filter(|character| *character >= 0x10000)
                .and_then(|character| read_i32(character.checked_add(HUB_CHARACTER_ID_OFFSET)?))
                == Some(class_id);
            let name = character_master_name(base, class_id, true)?;
            Some(Row::labelled(
                "Class",
                format_reincarnation_class(&name, rank, ranks, current),
                0,
            ))
        }
        STEP_NAME => {
            let name = recruiter_name(root)?;
            Some(match recruiter_keyboard_focus(base) {
                Some((_, key)) => Row {
                    opening: format!("Keyboard, {key}. Name, {name}."),
                    change: format!("{key}. Name, {name}."),
                    control: 0,
                },
                None => Row::labelled("Name", format!("{name}."), 0),
            })
        }
        STEP_CAPABILITY => capability_row(screen, root),
        STEP_STATS => {
            let (_, opening) = recruiter_stat_assignment_speech(root)?;
            Some(Row {
                change: recruiter_changed_value_message(2, &opening),
                opening,
                control: root.checked_add(RECRUITER_BONUS_LIST_OFFSET)?,
            })
        }
        STEP_ELEMENT => {
            let (_, selected) =
                recruiter_list_selection(root, RECRUITER_OPTIONAL_PAGE4_LIST_OFFSET, 4)?;
            Some(Row::labelled(
                "Element",
                format!("{}.", recruiter_element_label(selected)?),
                root.checked_add(RECRUITER_OPTIONAL_PAGE4_LIST_OFFSET)?,
            ))
        }
        STEP_PERSONALITY => {
            let list = RECRUITER_OPTIONAL_PAGE5_LIST_OFFSET;
            let (_, selected) = recruiter_list_selection(root, list, 64)?;
            Some(Row::labelled(
                "Personality",
                format!("{}.", recruiter_list_label(root, list, selected)?),
                root.checked_add(list)?,
            ))
        }
        STEP_COLOR => {
            let (selected, label) = recruiter_color_choice(root)?;
            let mut value = format!("{label}.");
            if let Some(looks) = read_i32(root.checked_add(RECRUITER_CLASS_ID_OFFSET)?)
                .and_then(|class_id| character_master_record(base, class_id))
                .and_then(|record| class_color_choice_look(record, selected))
            {
                push_sentence(&mut value, looks);
            }
            Some(Row::labelled(
                "Color",
                value,
                root.checked_add(RECRUITER_COLOR_LIST_OFFSET)?,
            ))
        }
        STEP_CONFIRM => confirm_row(base, root),
        STEP_COMPLETE | STEP_DISCARD => {
            let ids: &[u32] = if step == STEP_COMPLETE {
                &[COMPLETE_STRING_ID]
            } else {
                &[ITEMS_FULL_STRING_ID, DISCARD_STRING_ID]
            };
            let mut message = String::new();
            for id in ids {
                if let Some(text) = localized_ui_string_by_id(base, *id) {
                    push_sentence(&mut message, &text);
                }
            }
            (!message.is_empty()).then(|| Row {
                change: message.clone(),
                opening: message,
                control: 0,
            })
        }
        _ => None,
    }
}

/// Reads the reincarnation screen and returns the list it reads from, or 0.
pub(crate) unsafe fn poll_reincarnation(base: usize, frame: u64) -> usize {
    let Ok(mut state) = REINCARNATION.lock() else {
        return 0;
    };
    let live = live_screen(base).and_then(|screen| {
        Some((
            screen,
            read_i32(screen.checked_add(REINCARNATION_STEP_OFFSET)?)?,
        ))
    });
    let Some((screen, step)) = live else {
        *state = None;
        return 0;
    };
    let greeted = state
        .as_ref()
        .is_some_and(|progress| progress.screen == screen && progress.greeted);
    if !state
        .as_ref()
        .is_some_and(|progress| progress.screen == screen && progress.step == step)
    {
        log_line(&format!("reincarnation_step frame={frame} step={step}"));
        *state = Some(Progress {
            screen,
            step,
            step_frame: frame,
            spoken: None,
            greeted,
        });
    }
    let Some(progress) = state.as_mut() else {
        return 0;
    };
    let Some(row) = step_row(base, screen, step) else {
        return 0;
    };
    let control = row.control;
    if frame.saturating_sub(progress.step_frame) < SETTLE_FRAMES {
        return control;
    }
    if progress.spoken.as_ref() == Some(&row) {
        return control;
    }
    let mut message = if progress.spoken.is_some() {
        row.change.clone()
    } else {
        row.opening.clone()
    };
    if !progress.greeted && step == STEP_CLASS {
        message.push_str(
            " Left and right change the class, up and down its rank. F12 describes the class.",
        );
    }
    let interrupt = progress.greeted;
    progress.greeted = true;
    progress.spoken = Some(row);
    let spoken = speak(&message, interrupt);
    log_line(&format!(
        "reincarnation_speak frame={frame} step={step} speech={spoken} message={message:?}"
    ));
    control
}

/// The class that F12 describes while the screen is open.
pub(crate) unsafe fn reincarnation_class_id(base: usize) -> Option<i32> {
    let screen = live_screen(base)?;
    chosen_class(screen, screen.checked_sub(RECRUITER_EDITOR_OFFSET)?)
}
