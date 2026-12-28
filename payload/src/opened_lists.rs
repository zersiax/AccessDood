//! Lists of items stay silent when they open, if the row is the same as last
//! time or if opening takes a moment. This notices such a list and reads it.

use super::*;

/// A list that wasn't drawn for this long was closed.
const CLOSED_FRAMES: u64 = 20;
/// Other readers get this long to claim the list first.
const SETTLE_FRAMES: u64 = 3;
/// After this long, the list isn't new any more.
const OPENING_FRAMES: u64 = 40;
/// How long after a key press a list may open.
const KEY_PRESS_FRAMES: u64 = 90;
const MAX_LISTS: usize = 64;

#[derive(Clone, Copy, Debug)]
struct OpenedList {
    control: usize,
    opened: u64,
    last_drawn: u64,
    read: bool,
}

#[derive(Default)]
pub(crate) struct OpenedLists(Vec<OpenedList>);

impl OpenedLists {
    /// Notes that a list was drawn. True while it has just been opened by a
    /// key press and nothing has read it.
    pub(crate) fn drawn(&mut self, frame: u64, control: usize, key_press: u64) -> bool {
        let index = self.0.iter().position(|list| list.control == control);
        let index = index.unwrap_or_else(|| {
            if self.0.len() >= MAX_LISTS {
                self.0.remove(0);
            }
            self.0.push(OpenedList {
                control,
                opened: frame,
                last_drawn: frame,
                read: false,
            });
            self.0.len() - 1
        });
        let list = &mut self.0[index];
        if frame.saturating_sub(list.last_drawn) > CLOSED_FRAMES {
            list.opened = frame;
            list.read = false;
        }
        list.last_drawn = frame;
        let age = frame.saturating_sub(list.opened);
        // Moving through the list reads it anyway.
        if key_press > list.opened {
            list.read = true;
        }
        !list.read
            && key_press != 0
            && (SETTLE_FRAMES..=OPENING_FRAMES).contains(&age)
            && list.opened.saturating_sub(key_press) <= KEY_PRESS_FRAMES
    }

    pub(crate) fn mark_read(&mut self, control: usize) {
        if let Some(list) = self.0.iter_mut().find(|list| list.control == control) {
            list.read = true;
        }
    }
}

pub(crate) static OPENED_LISTS: Mutex<OpenedLists> = Mutex::new(OpenedLists(Vec::new()));

/// The selected row of a list of items that has just opened.
pub(crate) unsafe fn opened_list_candidate(
    base: usize,
    frame: u64,
    accesses: &[MenuControlAccess],
    key_press: u64,
    generation: u64,
) -> Option<MenuSpeechCandidate> {
    let mut lists = OPENED_LISTS.lock().ok()?;
    let opened = accesses
        .iter()
        .filter(|access| lists.drawn(access.frame, access.control, key_press))
        .collect::<Vec<_>>();
    drop(lists);
    opened
        .into_iter()
        .filter(|access| {
            menu_control_frame_is_recent(frame, access.frame, MENU_CONTROL_ACCESS_GRACE_FRAMES)
                && is_readable_range(access.control, MENU_SELECTED_FIELD_OFFSET + 8)
                && !is_active_shop_item_control(access.control)
                && !is_active_skill_shop_enhancement_control(access.control)
                && !innocent_shop_owns_control(access.control)
        })
        .filter_map(|access| {
            let count = read_i32(access.control + 0x0C)?;
            let selected = read_i32(access.control + MENU_SELECTED_FIELD_OFFSET)?;
            let filtered = shop_list_selection(base, access.control);
            if filtered.is_none()
                && (!(0..count).contains(&selected)
                    || (count > 128
                        && !is_long_record_list(Some(base), access.control, selected, count)))
            {
                return None;
            }
            let (layout, label) = selected_row_access_label(access.source, access.row)
                .or_else(|| record_row_access_label(base, access.control, selected))?;
            (layout == MenuControlLayout::Compact && is_useful_menu_label(&label)).then_some(
                MenuSpeechCandidate {
                    control: access.control,
                    selected,
                    count: filtered.map_or(count, |selection| selection.count),
                    label,
                    compact: true,
                    priority: 1,
                    access_call: access.call,
                    generation,
                    input_frame: key_press,
                },
            )
        })
        .max_by_key(|candidate| candidate.access_call)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_at(lists: &mut OpenedLists, frames: std::ops::Range<u64>, key: u64) -> Option<u64> {
        for frame in frames {
            if lists.drawn(frame, 0x10000, key) {
                lists.mark_read(0x10000);
                return Some(frame);
            }
        }
        None
    }

    #[test]
    fn a_list_is_read_each_time_it_opens() {
        let mut lists = OpenedLists::default();
        assert_eq!(read_at(&mut lists, 100..300, 95), Some(103));
        assert_eq!(read_at(&mut lists, 300..400, 95), None);
        // Closed, then opened again by another press.
        assert_eq!(read_at(&mut lists, 500..600, 460), Some(503));
    }

    #[test]
    fn lists_that_open_by_themselves_or_are_moved_through_are_left_alone() {
        let mut lists = OpenedLists::default();
        assert_eq!(read_at(&mut lists, 100..200, 0), None);
        assert_eq!(read_at(&mut lists, 500..600, 300), None);
        // A key press right after opening is read as a move.
        assert_eq!(read_at(&mut lists, 700..702, 690), None);
        assert_eq!(read_at(&mut lists, 702..800, 701), None);
    }
}
