//! Labels for lists that the shared menu narration does not cover.

use super::*;

const ROWS_OFFSET: usize = MENU_ENTRY_BASE_OFFSET;
const NARROW_ROW_STRIDE: usize = 0x10;
const LANGUAGES: usize = 5;
const PRIZE_CLAIMED_FLAG: u8 = 0x20;
const PRIZE_LOCKED_FLAG: u8 = 0x40;
const ITEM_INSTANCE_STRIDE: usize = 0x258;

const TROPHY_TABLE_PTR: usize = 0xA0_3CE8;
const TROPHY_TABLE_COUNT: usize = 0xA0_3CF0;
const TROPHY_STRIDE: usize = 0x2240;
const TROPHY_NAME: usize = 0x04;
const TROPHY_NAME_STRIDE: usize = 0xC4;
const TROPHY_LINES: usize = 0xDEC;
const TROPHY_LINE_COUNT: usize = 4;
const TROPHY_GRADE: usize = 0x223C;
const TROPHY_HIDDEN: usize = 0x223D;
const TROPHY_OBJECT_STRIDE: usize = 0x230;
const TROPHY_OBJECT_RECORD: usize = 0x228;
const TROPHY_FLAG_BASE: usize = 0x4FC_CB0E;
const TROPHY_FLAG_FIRST: usize = 0x4A9B;
const TROPHY_GRADE_STRING: u32 = 0x32A8;
const TROPHY_EARNED_STRING: u32 = 0x32AE;
const TROPHY_UNEARNED_STRING: u32 = 0x32AF;

const CONTENT_TABLE_PTR: usize = 0xA0_3D00;
const CONTENT_TABLE_COUNT: usize = 0xA0_3D08;
const CONTENT_STRIDE: usize = 0x4518;
const CONTENT_ID: usize = 0x04;
const CONTENT_NAME: usize = 0x08;
const CONTENT_NAME_STRIDE: usize = 0xC4;
const CONTENT_HELP: usize = 0x3DC;
const CONTENT_HELP_STRIDE: usize = 0x400;
const CONTENT_LINES: usize = 0x17DC;
const CONTENT_LINE_COUNT: usize = 3;
const CONTENT_ROW_STRIDE: usize = 0x310;
const CONTENT_ROW_ID: usize = 0x300;
const CONTENT_ROW_STATUS: usize = 0x30C;
const CONTENT_STATUS_PARTY_FULL: i32 = 0x14;
const CONTENT_PARTY_FULL_STRING: u32 = 0x3222;

const TEXT_LINE_STRIDE: usize = 0x104;

const WAREHOUSE_SLOTS: usize = 0x584_6EEC;
const WAREHOUSE_COUNT: i32 = 0x100;
const FARM_SLOT_STRIDE: usize = 0x60;
const FARM_MAX_COUNT: i32 = 10;
const FARM_TO_WAREHOUSE_CONTROL: usize = 0x1450 - 0x370;

const EDIT_OBJECT_VTABLE: usize = 0x98_D4C8;
const EDIT_OBJECT_STRIDE: usize = 0x338;
const EDIT_CONTROL_TO_OBJECTS: usize = 0xA330 - 0x88;
const EDIT_OBJECT_NAME: usize = 0x228;
const EDIT_OBJECT_PRICE: usize = 0x328;
const EDIT_OBJECT_BOUGHT: usize = 0x330;

const HOSPITAL_TABLE_PTR: usize = 0xA0_3970;
const HOSPITAL_TABLE_COUNT: usize = 0xA0_3978;
const HOSPITAL_STRIDE: usize = 0x14;
const HOSPITAL_CONTROL_TO_ITEMS: usize = 0x5E178 - 0xBD78;
const HOSPITAL_HP_TOTAL: usize = 0x584_6C60;
const HOSPITAL_SP_TOTAL: usize = 0x584_6C68;
const HOSPITAL_REVIVE_TOTAL: usize = 0x557_4A68;

const EXCHANGE_TABLE_PTR: usize = 0xA0_3988;
const EXCHANGE_TABLE_COUNT: usize = 0xA0_3990;
const EXCHANGE_STRIDE: usize = 0x0C;
const EXCHANGE_ITEMS: usize = 0x7AF_8850;
const EXCHANGE_POINT_TOTAL: usize = 0x584_6CF0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RecordRow {
    Trophy {
        record: usize,
    },
    Content {
        record: usize,
        status: i32,
    },
    Innocent {
        slot: usize,
    },
    EditPart {
        object: usize,
    },
    HospitalPrize {
        item: usize,
        needed: [u32; 3],
        flags: u8,
    },
    ExchangePrize {
        item: usize,
        points: u32,
        flags: u8,
    },
}

unsafe fn table(base: usize, pointer: usize, count: usize, stride: usize) -> Option<(usize, i32)> {
    let table = read_usize(base.checked_add(pointer)?)?;
    let count = i32::from(read_i16(base.checked_add(count)?)?);
    (table >= 0x10000
        && count > 0
        && is_readable_range(table, (count as usize).checked_mul(stride)?))
    .then_some((table, count))
}

fn element(start: usize, index: i32, stride: usize) -> Option<usize> {
    start.checked_add(usize::try_from(index).ok()?.checked_mul(stride)?)
}

fn sample_rows(selected: i32, count: i32) -> [i32; 4] {
    [0, 1.min(count - 1), count - 1, selected]
}

unsafe fn narrow_row_record(control: usize, index: i32) -> Option<usize> {
    let row = element(control.checked_add(ROWS_OFFSET)?, index, NARROW_ROW_STRIDE)?;
    if read_i32(row.checked_add(8)?)? != index {
        return None;
    }
    read_usize(row).filter(|record| *record >= 0x10000)
}

unsafe fn narrow_array_record(
    control: usize,
    selected: i32,
    count: i32,
    first: usize,
    stride: usize,
) -> Option<usize> {
    for index in sample_rows(selected, count) {
        if narrow_row_record(control, index)? != element(first, index, stride)? {
            return None;
        }
    }
    element(first, selected, stride)
}

unsafe fn trophy_row(base: usize, control: usize, selected: i32, count: i32) -> Option<RecordRow> {
    let (records, total) = table(base, TROPHY_TABLE_PTR, TROPHY_TABLE_COUNT, TROPHY_STRIDE)?;
    if count != total {
        return None;
    }
    let first = narrow_row_record(control, 0)?;
    narrow_array_record(control, selected, count, first, TROPHY_OBJECT_STRIDE)?;
    for index in sample_rows(selected, count) {
        let object = element(first, index, TROPHY_OBJECT_STRIDE)?;
        if read_usize(object.checked_add(TROPHY_OBJECT_RECORD)?)?
            != element(records, index, TROPHY_STRIDE)?
        {
            return None;
        }
    }
    Some(RecordRow::Trophy {
        record: element(records, selected, TROPHY_STRIDE)?,
    })
}

unsafe fn content_row(base: usize, control: usize, selected: i32, count: i32) -> Option<RecordRow> {
    let (records, total) = table(base, CONTENT_TABLE_PTR, CONTENT_TABLE_COUNT, CONTENT_STRIDE)?;
    if count > total {
        return None;
    }
    let mut focused = None;
    for index in sample_rows(selected, count) {
        let row = element(control.checked_add(ROWS_OFFSET)?, index, CONTENT_ROW_STRIDE)?;
        let id = read_u32(row.checked_add(CONTENT_ROW_ID)?)?;
        let mut record = None;
        for candidate in 0..total {
            let address = element(records, candidate, CONTENT_STRIDE)?;
            if read_u32(address.checked_add(CONTENT_ID)?)? == id {
                record = Some(address);
                break;
            }
        }
        let record = record?;
        let row_name = read_utf8_c_string(row, CONTENT_NAME_STRIDE)?;
        let mut name_matches = false;
        for language in 0..LANGUAGES {
            let address = record + CONTENT_NAME + language * CONTENT_NAME_STRIDE;
            name_matches |= read_utf8_c_string(address, CONTENT_NAME_STRIDE)
                .is_some_and(|name| name == row_name);
        }
        if !name_matches {
            return None;
        }
        if index == selected {
            focused = Some(RecordRow::Content {
                record,
                status: read_i32(row.checked_add(CONTENT_ROW_STATUS)?)?,
            });
        }
    }
    focused
}

unsafe fn warehouse_slot(base: usize, control: usize, selected: i32, count: i32) -> Option<usize> {
    if count != WAREHOUSE_COUNT {
        return None;
    }
    let first = base.checked_add(WAREHOUSE_SLOTS)?;
    narrow_array_record(
        control,
        selected,
        count,
        first,
        ITEM_INSTANCE_INNOCENT_STRIDE,
    )
}

unsafe fn farm_slot(base: usize, control: usize, selected: i32, count: i32) -> Option<usize> {
    if count > FARM_MAX_COUNT {
        return None;
    }
    let warehouse = control.checked_sub(FARM_TO_WAREHOUSE_CONTROL)?;
    if read_i32(warehouse.checked_add(0x0C)?)? != WAREHOUSE_COUNT {
        return None;
    }
    warehouse_slot(base, warehouse, 0, WAREHOUSE_COUNT)?;
    let first = narrow_row_record(control, 0)?;
    narrow_array_record(control, selected, count, first, FARM_SLOT_STRIDE)
}

unsafe fn edit_part_row(
    base: usize,
    control: usize,
    selected: i32,
    count: i32,
) -> Option<RecordRow> {
    let first = control.checked_add(EDIT_CONTROL_TO_OBJECTS)?;
    let object = narrow_array_record(control, selected, count, first, EDIT_OBJECT_STRIDE)?;
    (read_usize(object)? == base.checked_add(EDIT_OBJECT_VTABLE)?)
        .then_some(RecordRow::EditPart { object })
}

unsafe fn hospital_prize_row(
    base: usize,
    control: usize,
    selection: &ShopListSelection,
) -> Option<RecordRow> {
    let index = selection.physical_index;
    let items = control.checked_add(HOSPITAL_CONTROL_TO_ITEMS)?;
    if selection.item_record != element(items, index, ITEM_INSTANCE_STRIDE)? {
        return None;
    }
    let (records, total) = table(
        base,
        HOSPITAL_TABLE_PTR,
        HOSPITAL_TABLE_COUNT,
        HOSPITAL_STRIDE,
    )?;
    if index >= total {
        return None;
    }
    let record = element(records, index, HOSPITAL_STRIDE)?;
    let needed = [
        read_u32(record)?,
        read_u32(record.checked_add(0x04)?)?,
        read_i16(record.checked_add(0x0C)?)? as u16 as u32,
    ];
    for (field, value) in needed.iter().enumerate() {
        if read_u32(selection.row.checked_add(0x08 + field * 4)?)? != *value {
            return None;
        }
    }
    Some(RecordRow::HospitalPrize {
        item: selection.item_record,
        needed,
        flags: read_u8(selection.row.checked_add(0x20)?)?,
    })
}

unsafe fn exchange_prize_row(base: usize, selection: &ShopListSelection) -> Option<RecordRow> {
    let index = selection.physical_index;
    let items = base.checked_add(EXCHANGE_ITEMS)?;
    if selection.item_record != element(items, index, ITEM_INSTANCE_STRIDE)? {
        return None;
    }
    let (records, total) = table(
        base,
        EXCHANGE_TABLE_PTR,
        EXCHANGE_TABLE_COUNT,
        EXCHANGE_STRIDE,
    )?;
    if index >= total {
        return None;
    }
    let points = read_i16(element(records, index, EXCHANGE_STRIDE)?)? as u16 as u32;
    if read_u32(selection.row.checked_add(0x08)?)? != points {
        return None;
    }
    Some(RecordRow::ExchangePrize {
        item: selection.item_record,
        points,
        flags: read_u8(selection.row.checked_add(0x20)?)?,
    })
}

pub(crate) unsafe fn resolve_record_row(
    base: usize,
    control: usize,
    selected: i32,
) -> Option<RecordRow> {
    if let Some(selection) = shop_list_selection(base, control) {
        if selection.selected != selected {
            return None;
        }
        return hospital_prize_row(base, control, &selection)
            .or_else(|| exchange_prize_row(base, &selection));
    }
    let count = read_i32(control.checked_add(0x0C)?)?;
    if count <= 0 || count > WAREHOUSE_COUNT || selected < 0 || selected >= count {
        return None;
    }
    trophy_row(base, control, selected, count)
        .or_else(|| edit_part_row(base, control, selected, count))
        .or_else(|| {
            warehouse_slot(base, control, selected, count)
                .or_else(|| farm_slot(base, control, selected, count))
                .map(|slot| RecordRow::Innocent { slot })
        })
        .or_else(|| content_row(base, control, selected, count))
}

pub(crate) unsafe fn is_long_record_list(
    base: Option<usize>,
    control: usize,
    selected: i32,
    count: i32,
) -> bool {
    selected >= 0
        && selected < count
        && base.is_some_and(|base| warehouse_slot(base, control, selected, count).is_some())
}

unsafe fn localized_field(
    base: usize,
    start: usize,
    language_stride: usize,
    minimum: usize,
) -> Option<String> {
    for language in battle_language_candidates(battle_selected_language(base)) {
        if language >= LANGUAGES {
            continue;
        }
        let address = start.checked_add(language.checked_mul(language_stride)?)?;
        if let Some(text) = read_utf8_c_string(address, language_stride)
            .and_then(|text| normalize_item_description(&text))
            .and_then(|text| item_label_with_min_alphanumeric(&text, minimum))
        {
            return Some(text);
        }
    }
    None
}

unsafe fn localized_lines(base: usize, start: usize, lines: usize) -> Vec<String> {
    (0..lines)
        .filter_map(|line| {
            localized_field(
                base,
                start.checked_add(line * LANGUAGES * TEXT_LINE_STRIDE)?,
                TEXT_LINE_STRIDE,
                1,
            )
        })
        .collect()
}

pub(crate) fn trophy_flag_position(id: u32) -> (usize, u8) {
    let bit = TROPHY_FLAG_FIRST + id as usize;
    (bit >> 3, 1 << (bit & 7))
}

unsafe fn trophy_is_earned(base: usize, record: usize) -> Option<bool> {
    let id = read_u32(record)?;
    if id > 1024 {
        return None;
    }
    let (byte, mask) = trophy_flag_position(id);
    Some(read_u8(base.checked_add(TROPHY_FLAG_BASE)?.checked_add(byte)?)? & mask != 0)
}

unsafe fn trophy_label(base: usize, record: usize) -> Option<String> {
    let earned = trophy_is_earned(base, record)?;
    let status = if earned {
        localized_ui_string_by_id(base, TROPHY_EARNED_STRING).unwrap_or_else(|| "Earned".into())
    } else {
        localized_ui_string_by_id(base, TROPHY_UNEARNED_STRING).unwrap_or_else(|| "Unearned".into())
    };
    // The screen shows question marks for these; do not reveal the name.
    if !earned && read_u8(record.checked_add(TROPHY_HIDDEN)?)? != 0 {
        return Some(format!("Hidden trophy, {}", status));
    }
    let name = localized_field(
        base,
        record.checked_add(TROPHY_NAME)?,
        TROPHY_NAME_STRIDE,
        2,
    )?;
    let grade = read_u8(record.checked_add(TROPHY_GRADE)?)?;
    let grade = (1..=4)
        .contains(&grade)
        .then(|| localized_ui_string_by_id(base, TROPHY_GRADE_STRING + u32::from(grade)))
        .flatten();
    Some(match grade {
        Some(grade) => format!("{}, {}, {}", name, grade, status),
        None => format!("{}, {}", name, status),
    })
}

pub(crate) unsafe fn innocent_label(base: usize, slot: usize) -> Option<String> {
    let id = read_u32(slot.checked_add(ITEM_INSTANCE_INNOCENT_ID_OFFSET)?)?;
    if id == 0 {
        return Some("Empty slot".to_string());
    }
    let master = innocent_master_record(base, id)?;
    let state = read_u8(slot.checked_add(ITEM_INSTANCE_INNOCENT_STATE_OFFSET)?)?;
    let value = item_innocent_display_value(
        read_i32(master)?,
        read_i32(slot.checked_add(ITEM_INSTANCE_INNOCENT_VALUE_OFFSET)?)?,
        state,
    )?;
    Some(format!(
        "{} {}, {}",
        innocent_master_localized_name(base, master)?,
        value,
        if state != 0 { "subdued" } else { "not subdued" }
    ))
}

unsafe fn record_row_label(base: usize, row: RecordRow) -> Option<(MenuControlLayout, String)> {
    let label = match row {
        RecordRow::Trophy { record } => trophy_label(base, record)?,
        RecordRow::Content { record, .. } => localized_field(
            base,
            record.checked_add(CONTENT_NAME)?,
            CONTENT_NAME_STRIDE,
            2,
        )?,
        RecordRow::Innocent { slot } => innocent_label(base, slot)?,
        RecordRow::EditPart { object } => {
            read_utf8_c_string(object.checked_add(EDIT_OBJECT_NAME)?, 0x100)
                .and_then(|name| normalize_item_description(&name))
                .and_then(|name| item_label_with_min_alphanumeric(&name, 1))?
        }
        // Compact layout lets the shared item description follow the prize.
        RecordRow::HospitalPrize { item, .. } | RecordRow::ExchangePrize { item, .. } => {
            let (label, _) = item_instance_menu_label(base, item, false)?;
            return Some((MenuControlLayout::Compact, label));
        }
    };
    Some((MenuControlLayout::Custom, label))
}

pub(crate) unsafe fn record_row_access_label(
    base: usize,
    control: usize,
    selected: i32,
) -> Option<(MenuControlLayout, String)> {
    record_row_label(base, resolve_record_row(base, control, selected)?)
}

pub(crate) fn format_prize_status(needed: &[(u64, u64, &str)], flags: u8) -> String {
    if flags & PRIZE_CLAIMED_FLAG != 0 {
        return "Already claimed.".to_string();
    }
    if flags & PRIZE_LOCKED_FLAG == 0 {
        return "Ready to claim.".to_string();
    }
    let parts = needed
        .iter()
        .filter(|(target, _, _)| *target > 0)
        .map(|(target, current, unit)| format!("{} {}, you have {}", target, unit, current))
        .collect::<Vec<_>>();
    if parts.is_empty() {
        "Not available yet.".to_string()
    } else {
        format!("Needs {}.", parts.join("; "))
    }
}

unsafe fn record_row_detail(base: usize, row: RecordRow) -> Option<String> {
    match row {
        RecordRow::Trophy { record } => {
            if !trophy_is_earned(base, record)? && read_u8(record.checked_add(TROPHY_HIDDEN)?)? != 0
            {
                return None;
            }
            let lines = localized_lines(base, record.checked_add(TROPHY_LINES)?, TROPHY_LINE_COUNT);
            (!lines.is_empty()).then(|| lines.join(" "))
        }
        RecordRow::Content { record, status } => {
            let mut parts = Vec::new();
            if status == CONTENT_STATUS_PARTY_FULL {
                parts.push(
                    localized_ui_string_by_id(base, CONTENT_PARTY_FULL_STRING)
                        .unwrap_or_else(|| "Cannot be received right now.".into()),
                );
            } else if status != 0 {
                // The screen greys the row out for every nonzero status.
                parts.push("Cannot be received right now.".to_string());
            }
            parts.extend(localized_field(
                base,
                record.checked_add(CONTENT_HELP)?,
                CONTENT_HELP_STRIDE,
                1,
            ));
            parts.extend(localized_lines(
                base,
                record.checked_add(CONTENT_LINES)?,
                CONTENT_LINE_COUNT,
            ));
            (!parts.is_empty()).then(|| parts.join(" "))
        }
        RecordRow::Innocent { slot } => {
            let id = read_u32(slot.checked_add(ITEM_INSTANCE_INNOCENT_ID_OFFSET)?)?;
            innocent_master_localized_description(base, innocent_master_record(base, id)?)
        }
        RecordRow::EditPart { object } => {
            if read_u8(object.checked_add(EDIT_OBJECT_BOUGHT)?)? != 0 {
                return Some("Already bought.".to_string());
            }
            let price = read_i32(object.checked_add(EDIT_OBJECT_PRICE)?)?;
            (price >= 0).then(|| format!("{} HL.", price))
        }
        RecordRow::HospitalPrize { needed, flags, .. } => Some(format_prize_status(
            &[
                (
                    needed[0].into(),
                    read_u64(base.checked_add(HOSPITAL_HP_TOTAL)?)?,
                    "HP healed",
                ),
                (
                    needed[1].into(),
                    read_u64(base.checked_add(HOSPITAL_SP_TOTAL)?)?,
                    "SP healed",
                ),
                (
                    needed[2].into(),
                    read_u32(base.checked_add(HOSPITAL_REVIVE_TOTAL)?)?.into(),
                    "revives",
                ),
            ],
            flags,
        )),
        RecordRow::ExchangePrize { points, flags, .. } => Some(format_prize_status(
            &[(
                points.into(),
                read_u64(base.checked_add(EXCHANGE_POINT_TOTAL)?)?,
                "points",
            )],
            flags,
        )),
    }
}

pub(crate) unsafe fn record_row_detail_for_candidate(
    candidate: &MenuSpeechCandidate,
) -> Option<String> {
    let base = module_base().ok()?;
    let row = resolve_record_row(base, candidate.control, candidate.selected)?;
    // The cursor may have moved since the label was chosen.
    if record_row_label(base, row)?.1 != candidate.label {
        return None;
    }
    record_row_detail(base, row)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Image(Vec<u64>);

    impl Image {
        fn new(len: usize) -> Self {
            Self(vec![0; len / 8 + 1])
        }
        fn base(&self) -> usize {
            self.0.as_ptr() as usize
        }
        fn put<T>(&mut self, offset: usize, value: T) {
            assert!(offset + std::mem::size_of::<T>() <= self.0.len() * 8);
            unsafe { ptr::write_unaligned((self.base() + offset) as *mut T, value) }
        }
        fn text(&mut self, offset: usize, value: &str) {
            for (index, byte) in value.bytes().chain([0]).enumerate() {
                self.put(offset + index, byte);
            }
        }
        fn narrow_rows(&mut self, control: usize, count: i32, first: usize, stride: usize) {
            self.put(control + 0x0C, count);
            for index in 0..count as usize {
                let row = control + ROWS_OFFSET + index * NARROW_ROW_STRIDE;
                self.put(row, first + index * stride);
                self.put(row + 8, index as i32);
            }
        }
    }

    const HEAP: usize = 0x7C0_0000;

    fn image() -> Image {
        Image::new(HEAP + 0x20_0000)
    }

    #[test]
    fn unrelated_lists_stay_silent() {
        let mut game = image();
        let (base, control) = (game.base(), HEAP);
        game.narrow_rows(control, 12, base + HEAP + 0x10_0000, 0x40);
        for selected in [-1, 0, 5, 11, 12] {
            assert_eq!(
                unsafe { resolve_record_row(base, base + control, selected) },
                None
            );
        }
    }

    #[test]
    fn warehouse_and_farm_rows_are_innocent_slots() {
        let mut game = image();
        let base = game.base();
        let warehouse = HEAP + 0x370;
        let farm = HEAP + 0x1450;
        let farm_slots = base + HEAP + 0x10_0000;
        game.narrow_rows(warehouse, 256, base + WAREHOUSE_SLOTS, 0x14);
        game.narrow_rows(farm, 10, farm_slots, FARM_SLOT_STRIDE);
        let resolve = |control: usize, selected| unsafe {
            resolve_record_row(base, base + control, selected)
        };
        assert_eq!(
            resolve(warehouse, 200),
            Some(RecordRow::Innocent {
                slot: base + WAREHOUSE_SLOTS + 200 * 0x14
            })
        );
        assert_eq!(
            resolve(farm, 3),
            Some(RecordRow::Innocent {
                slot: farm_slots + 3 * FARM_SLOT_STRIDE
            })
        );
        assert_eq!(
            unsafe { record_row_access_label(base, base + farm, 3) },
            Some((MenuControlLayout::Custom, "Empty slot".to_string()))
        );
        assert!(unsafe { is_long_record_list(Some(base), base + warehouse, 200, 256) });
        assert!(!unsafe { is_long_record_list(Some(base), base + warehouse, 256, 256) });
        assert!(!unsafe { is_long_record_list(None, base + warehouse, 200, 256) });

        // Without its warehouse neighbour the farm list is not identified.
        game.put(warehouse + 0x0C, 255i32);
        assert_eq!(unsafe { resolve_record_row(base, base + farm, 3) }, None);
    }

    #[test]
    fn innocent_slot_speaks_name_value_and_state() {
        let mut game = image();
        let base = game.base();
        let warehouse = HEAP + 0x370;
        let master = HEAP + 0x10_0000;
        game.narrow_rows(warehouse, 256, base + WAREHOUSE_SLOTS, 0x14);
        game.put(0xA0_3808, base + master);
        game.put(0xA0_3810, 1i32);
        game.put(master, 100i32);
        game.put(master + 0x04, 7u32);
        game.text(master + 0x0A + 0x40, "Dietician");
        let slot = WAREHOUSE_SLOTS + 0x14;
        game.put(slot, 7u32);
        game.put(slot + 4, 20i32);
        game.put(slot + 0x13, 1u8);
        assert_eq!(
            unsafe { record_row_access_label(base, base + warehouse, 1) }.map(|row| row.1),
            Some("Dietician 40, subdued".to_string())
        );
    }

    #[test]
    fn trophies_hide_unearned_secrets() {
        let mut game = image();
        let base = game.base();
        let control = HEAP + 0x88;
        let objects = HEAP + 0x1_0000;
        let records = HEAP + 0x10_0000;
        game.put(TROPHY_TABLE_PTR, base + records);
        game.put(TROPHY_TABLE_COUNT, 3i16);
        game.narrow_rows(control, 3, base + objects, TROPHY_OBJECT_STRIDE);
        for index in 0..3usize {
            let record = records + index * TROPHY_STRIDE;
            game.put(
                objects + index * TROPHY_OBJECT_STRIDE + TROPHY_OBJECT_RECORD,
                base + record,
            );
            game.put(record, index as u32 + 1);
            game.text(
                record + TROPHY_NAME + TROPHY_NAME_STRIDE,
                "Founding an Army",
            );
            game.text(record + TROPHY_LINES + TEXT_LINE_STRIDE, "Clear Ep. 2.");
        }
        game.put(records + TROPHY_STRIDE + TROPHY_HIDDEN, 1u8);
        let say = |index| unsafe {
            let row = resolve_record_row(base, base + control, index).unwrap();
            (
                record_row_label(base, row).unwrap().1,
                record_row_detail(base, row),
            )
        };
        assert_eq!(
            say(0),
            (
                "Founding an Army, Unearned".to_string(),
                Some("Clear Ep. 2.".to_string())
            )
        );
        assert_eq!(say(1), ("Hidden trophy, Unearned".to_string(), None));

        let (byte, mask) = trophy_flag_position(2);
        game.put(TROPHY_FLAG_BASE + byte, mask);
        let row = unsafe { resolve_record_row(base, base + control, 1) }.unwrap();
        assert_eq!(
            unsafe { record_row_label(base, row) }.unwrap().1,
            "Founding an Army, Earned"
        );
    }

    #[test]
    fn trophy_flag_matches_the_renderer_arithmetic() {
        for id in 1..=51u32 {
            let (byte, mask) = trophy_flag_position(id);
            assert_eq!(byte, (id as usize + 0x4A9B) >> 3);
            assert_eq!(mask, 1 << ((id + 3) & 7));
        }
    }

    #[test]
    fn special_content_needs_matching_id_and_name() {
        let mut game = image();
        let base = game.base();
        let control = HEAP + 0x80;
        let records = HEAP + 0x10_0000;
        game.put(CONTENT_TABLE_PTR, base + records);
        game.put(CONTENT_TABLE_COUNT, 2i16);
        game.put(control + 0x0C, 2i32);
        for (index, name) in ["Weapon Starter Set", "Gift of Hell"].iter().enumerate() {
            let record = records + index * CONTENT_STRIDE;
            let row = control + ROWS_OFFSET + index * CONTENT_ROW_STRIDE;
            game.put(record + CONTENT_ID, 600_000 + index as u32);
            game.text(record + CONTENT_NAME + CONTENT_NAME_STRIDE, name);
            game.text(record + CONTENT_HELP + CONTENT_HELP_STRIDE, "Help.");
            game.text(record + CONTENT_LINES + TEXT_LINE_STRIDE, "Line.");
            game.text(row, name);
            game.put(row + CONTENT_ROW_ID, 600_000 + index as u32);
        }
        game.put(
            control + ROWS_OFFSET + CONTENT_ROW_STRIDE + CONTENT_ROW_STATUS,
            1i32,
        );
        let row = unsafe { resolve_record_row(base, base + control, 1) }.unwrap();
        assert_eq!(
            unsafe { record_row_label(base, row) }.unwrap().1,
            "Gift of Hell"
        );
        assert_eq!(
            unsafe { record_row_detail(base, row) }.as_deref(),
            Some("Cannot be received right now. Help. Line.")
        );
        game.text(control + ROWS_OFFSET, "Something else");
        assert_eq!(unsafe { resolve_record_row(base, base + control, 1) }, None);
    }

    #[test]
    fn netherworld_edit_parts_speak_price_or_bought() {
        let mut game = image();
        let base = game.base();
        let control = HEAP + 0x88;
        let objects = HEAP + 0xA330;
        game.narrow_rows(control, 17, base + objects, EDIT_OBJECT_STRIDE);
        let object = objects + 4 * EDIT_OBJECT_STRIDE;
        assert_eq!(unsafe { resolve_record_row(base, base + control, 4) }, None);
        game.put(object, base + EDIT_OBJECT_VTABLE);
        game.text(object + EDIT_OBJECT_NAME, "Lava");
        game.put(object + EDIT_OBJECT_PRICE, 60_000i32);
        let row = unsafe { resolve_record_row(base, base + control, 4) }.unwrap();
        assert_eq!(unsafe { record_row_label(base, row) }.unwrap().1, "Lava");
        assert_eq!(
            unsafe { record_row_detail(base, row) }.as_deref(),
            Some("60000 HL.")
        );
        game.put(object + EDIT_OBJECT_BOUGHT, 1u8);
        assert_eq!(
            unsafe { record_row_detail(base, row) }.as_deref(),
            Some("Already bought.")
        );
    }

    fn put_item_list(game: &mut Image, control: usize, count: i32, items: usize) {
        let base = game.base();
        let master = HEAP + 0x1F_0000;
        game.put(0xA0_38C8, base + master);
        game.put(0xA0_38D0, 1i32);
        game.put(master + 0x48, 1701u32);
        game.put(control, base + SHOP_ITEM_LIST_VTABLE_OFFSET);
        game.put(control + 0x0C, count);
        for index in 0..count as usize {
            let item = items + index * ITEM_INSTANCE_STRIDE;
            game.put(item + ITEM_INSTANCE_ID_OFFSET, 1701u32);
            game.put(
                control + ROWS_OFFSET + index * SHOP_ITEM_ENTRY_STRIDE,
                base + item,
            );
        }
    }

    #[test]
    fn hospital_prizes_speak_their_requirement() {
        let mut game = image();
        let base = game.base();
        let control = HEAP + 0xBD78;
        put_item_list(&mut game, control, 2, HEAP + 0x5E178);
        let table = HEAP + 0x1E_0000;
        game.put(HOSPITAL_TABLE_PTR, base + table);
        game.put(HOSPITAL_TABLE_COUNT, 2i16);
        game.put(table + HOSPITAL_STRIDE, 3200u32);
        let row = control + ROWS_OFFSET + SHOP_ITEM_ENTRY_STRIDE;
        game.put(row + 0x08, 3200u32);
        game.put(row + 0x20, PRIZE_LOCKED_FLAG);
        game.put(HOSPITAL_HP_TOTAL, 150u64);
        game.put(control + MENU_SELECTED_FIELD_OFFSET, 1i32);
        let resolved = unsafe { resolve_record_row(base, base + control, 1) }.unwrap();
        assert_eq!(
            resolved,
            RecordRow::HospitalPrize {
                item: base + HEAP + 0x5E178 + ITEM_INSTANCE_STRIDE,
                needed: [3200, 0, 0],
                flags: PRIZE_LOCKED_FLAG,
            }
        );
        assert_eq!(
            unsafe { record_row_detail(base, resolved) }.as_deref(),
            Some("Needs 3200 HP healed, you have 150.")
        );
        // A row that disagrees with the table is some other item list.
        game.put(row + 0x08, 3201u32);
        assert_eq!(unsafe { resolve_record_row(base, base + control, 1) }, None);
    }

    #[test]
    fn point_exchange_is_identified_by_its_global_items() {
        let mut game = image();
        let base = game.base();
        let control = HEAP + 0x80;
        put_item_list(&mut game, control, 1, EXCHANGE_ITEMS);
        let table = HEAP + 0x1E_0000;
        game.put(EXCHANGE_TABLE_PTR, base + table);
        game.put(EXCHANGE_TABLE_COUNT, 1i16);
        game.put(table, 10u16);
        game.put(control + ROWS_OFFSET + 0x08, 10u32);
        game.put(EXCHANGE_POINT_TOTAL, 12u64);
        let row = unsafe { resolve_record_row(base, base + control, 0) }.unwrap();
        assert_eq!(
            unsafe { record_row_detail(base, row) }.as_deref(),
            Some("Ready to claim.")
        );
    }

    #[test]
    fn prize_status_wording() {
        let needed = [
            (3_840_000, 5, "HP healed"),
            (0, 9, "SP healed"),
            (300, 2, "revives"),
        ];
        assert_eq!(
            format_prize_status(&needed, PRIZE_LOCKED_FLAG),
            "Needs 3840000 HP healed, you have 5; 300 revives, you have 2."
        );
        assert_eq!(
            format_prize_status(&needed, PRIZE_CLAIMED_FLAG),
            "Already claimed."
        );
        assert_eq!(format_prize_status(&needed, 0), "Ready to claim.");
    }
}
