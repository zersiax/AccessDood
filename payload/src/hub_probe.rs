//! Hub position sampling for testers.

use super::*;

pub(crate) const PAGE_EXECUTE_WRITECOPY: u32 = 0x80;

pub(crate) const PAGE_READWRITE: u32 = 0x04;

pub(crate) const PAGE_WRITECOPY: u32 = 0x08;

pub(crate) const STRING_TRACE_FRAMES: u64 = 300;

pub(crate) const BATTLE_UI_TRACE_FRAMES: u64 = 3_600;

pub(crate) const HUB_POSITION_PROBE_MAX_SAMPLES: usize = 100_000;

pub(crate) const HUB_POSITION_PROBE_MAX_ABS_VALUE: f32 = 2_000.0;

pub(crate) const HUB_POSITION_INTEGER_PROBE_MAX_SAMPLES: usize = 200_000;

pub(crate) const HUB_POSITION_INTEGER_PROBE_MAX_ABS_VALUE: i32 = 2_000;

pub(crate) const HUB_POSITION_FLOAT_SAMPLES_PER_REGION: usize = 256;

pub(crate) const HUB_POSITION_FLOAT_SAMPLES_PER_ALLOCATION: usize = 1_024;

pub(crate) const HUB_POSITION_SCAN_SEGMENTS_PER_REGION: usize = 16;

pub(crate) const HUB_POSITION_SCAN_BYTES_PER_SEGMENT: usize = 64 * 1024;

pub(crate) const HUB_POSITION_PROFILE_POLL_INTERVAL_FRAMES: u64 = 3;

pub(crate) const HUB_POSITION_FINAL_IDLE_DURATION: Duration = Duration::from_secs(2);

pub(crate) const GAME_TEXT_RVA_START: usize = 0x0000_1000;

pub(crate) const GAME_TEXT_RVA_END: usize = 0x008C_DC00;

pub(crate) const GAME_RDATA_RVA_START: usize = 0x008C_E000;

pub(crate) const GAME_RDATA_RVA_END: usize = 0x009F_FAC4;

pub(crate) static TABLE_DUMPED: AtomicBool = AtomicBool::new(false);

pub(crate) static STRING_TRACE_UNTIL_FRAME: AtomicU64 = AtomicU64::new(0);

pub(crate) static HUB_POSITION_PROBE_BASELINE: OnceLock<Mutex<Option<Vec<HubPositionSample>>>> =
    OnceLock::new();

pub(crate) static HUB_POSITION_WATCHED_ADDRESSES: OnceLock<Mutex<Vec<usize>>> = OnceLock::new();

pub(crate) static HUB_POSITION_WATCH_LAST_SNAPSHOT: OnceLock<Mutex<HashMap<usize, [f32; 3]>>> =
    OnceLock::new();

pub(crate) static HUB_POSITION_PROBE_PENDING_COMPARE: AtomicU64 = AtomicU64::new(0);

#[derive(Clone)]
pub(crate) struct HubPositionCluster {
    pub(crate) start_address: usize,
    pub(crate) end_address: usize,
    pub(crate) samples: Vec<(usize, [f32; 3], [f32; 3], f32)>,
    pub(crate) total_delta: f32,
}

pub(crate) struct HubPositionProfile {
    pub(crate) phase: HubPositionProfilePhase,
    pub(crate) armed_frame: u64,
    pub(crate) first_start_frame: u64,
    pub(crate) first_end_frame: u64,
    pub(crate) second_start_frame: u64,
    pub(crate) second_end_frame: u64,
    pub(crate) final_idle_started_at: Option<Instant>,
    pub(crate) first_input_mask: u64,
    pub(crate) second_input_mask: u64,
    pub(crate) last_sample_frame: u64,
    pub(crate) candidates: Vec<HubTrackedScalar>,
}

impl HubPositionProfile {
    pub(crate) fn armed(frame: u64) -> Self {
        Self {
            phase: HubPositionProfilePhase::AwaitingFirstMovement,
            armed_frame: frame,
            first_start_frame: 0,
            first_end_frame: 0,
            second_start_frame: 0,
            second_end_frame: 0,
            final_idle_started_at: None,
            first_input_mask: 0,
            second_input_mask: 0,
            last_sample_frame: frame,
            candidates: Vec::new(),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum HubPositionSampleBucket {
    IdleBefore,
    SecondMovement,
    IdleAfter,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum HubPositionProfileAction {
    None,
    CaptureFirstEndpoint,
    LogCheckpoint,
    Finalize,
}

#[derive(Clone)]
pub(crate) struct HubPositionVectorScore {
    pub(crate) encoding: HubPositionScalarEncoding,
    pub(crate) start_address: usize,
    pub(crate) values: [f32; 3],
    pub(crate) first_net: [f32; 3],
    pub(crate) second_net: [f32; 3],
    pub(crate) first_magnitude: f32,
    pub(crate) second_magnitude: f32,
    pub(crate) first_coherence: f32,
    pub(crate) second_coherence: f32,
    pub(crate) idle_abs: f32,
    pub(crate) orthogonality: f32,
    pub(crate) score: f32,
}

#[derive(Default)]
pub(crate) struct HubPositionReadCache {
    pub(crate) initialized: bool,
    pub(crate) region_start: usize,
    pub(crate) region_end: usize,
    pub(crate) readable: bool,
}

#[derive(Clone)]
pub(crate) struct HubIntegerPositionSample {
    pub(crate) address: usize,
    pub(crate) values: [i32; 3],
}

#[derive(Clone, Copy)]
pub(crate) struct HubReadableRegion {
    pub(crate) base: usize,
    pub(crate) size: usize,
    pub(crate) allocation: usize,
}

#[derive(Clone, Copy)]
pub(crate) struct HubScanExclusion {
    pub(crate) start: usize,
    pub(crate) end: usize,
}

#[derive(Clone)]
pub(crate) struct TownRuntimeRecord {
    pub(crate) index: usize,
    pub(crate) id: i32,
    pub(crate) character_id: i32,
    pub(crate) level: i32,
    pub(crate) x: i32,
    pub(crate) y: i32,
    pub(crate) name: String,
}

pub(crate) fn hub_position_probe_baseline() -> &'static Mutex<Option<Vec<HubPositionSample>>> {
    HUB_POSITION_PROBE_BASELINE.get_or_init(|| Mutex::new(None))
}

pub(crate) fn hub_position_watched_addresses() -> &'static Mutex<Vec<usize>> {
    HUB_POSITION_WATCHED_ADDRESSES.get_or_init(|| Mutex::new(Vec::new()))
}

#[allow(dead_code)]
pub(crate) fn hub_position_watch_last_snapshot() -> &'static Mutex<HashMap<usize, [f32; 3]>> {
    HUB_POSITION_WATCH_LAST_SNAPSHOT.get_or_init(|| Mutex::new(HashMap::new()))
}

pub(crate) fn describe_hub_movement_mask(mask: u64) -> String {
    INPUT_WATCH_KEYS
        .iter()
        .enumerate()
        .filter_map(|(index, (_vk, name))| {
            if (mask & (1u64 << index)) != 0 {
                Some(*name)
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

pub(crate) fn hub_movement_axes(mask: u64) -> u8 {
    let mut axes = 0u8;
    for (index, (_vk, name)) in INPUT_WATCH_KEYS.iter().enumerate() {
        if (mask & (1u64 << index)) == 0 {
            continue;
        }
        if matches!(*name, "A" | "D" | "Left" | "Right") {
            axes |= 1;
        } else if matches!(*name, "S" | "W" | "Down" | "Up") {
            axes |= 2;
        }
    }
    axes
}

pub(crate) fn hub_movement_masks_are_perpendicular(first: u64, second: u64) -> bool {
    matches!(
        (hub_movement_axes(first), hub_movement_axes(second)),
        (1, 2) | (2, 1)
    )
}

pub(crate) unsafe fn advance_hub_position_profile(
    profile: &mut HubPositionProfile,
    frame: u64,
    movement_mask: u64,
) -> HubPositionProfileAction {
    match profile.phase {
        HubPositionProfilePhase::AwaitingFirstMovement => {
            if movement_mask != 0 {
                profile.phase = HubPositionProfilePhase::FirstMovement;
                profile.first_start_frame = frame;
                profile.first_input_mask = movement_mask;
                log_line(&format!(
                    "hub_position_phase first_movement_start frame={} input={}",
                    frame,
                    describe_hub_movement_mask(movement_mask)
                ));
            }
        }
        HubPositionProfilePhase::FirstMovement => {
            profile.first_input_mask |= movement_mask;
            if movement_mask == 0 {
                profile.phase = HubPositionProfilePhase::CapturingFirstEndpoint;
                profile.first_end_frame = frame;
                log_line(&format!(
                    "hub_position_phase first_movement_end frame={} duration={} input={}",
                    frame,
                    frame.saturating_sub(profile.first_start_frame),
                    describe_hub_movement_mask(profile.first_input_mask)
                ));
                return HubPositionProfileAction::CaptureFirstEndpoint;
            }
        }
        HubPositionProfilePhase::CapturingFirstEndpoint => {}
        HubPositionProfilePhase::AwaitingSecondMovement => {
            if movement_mask == 0 {
                sample_hub_position_candidates(profile, HubPositionSampleBucket::IdleBefore, frame);
            } else if hub_movement_masks_are_perpendicular(profile.first_input_mask, movement_mask)
            {
                profile.phase = HubPositionProfilePhase::SecondMovement;
                profile.second_start_frame = frame;
                profile.second_input_mask = movement_mask;
                sample_hub_position_candidates(
                    profile,
                    HubPositionSampleBucket::SecondMovement,
                    frame,
                );
                log_line(&format!(
                    "hub_position_phase second_movement_start frame={} input={}",
                    frame,
                    describe_hub_movement_mask(movement_mask)
                ));
            } else {
                refresh_hub_position_candidates(profile, frame);
            }
        }
        HubPositionProfilePhase::SecondMovement => {
            profile.second_input_mask |= movement_mask;
            sample_hub_position_candidates(profile, HubPositionSampleBucket::SecondMovement, frame);
            if movement_mask == 0 {
                profile.phase = HubPositionProfilePhase::FinalIdle;
                profile.second_end_frame = frame;
                profile.final_idle_started_at = Some(Instant::now());
                log_line(&format!(
                    "hub_position_phase second_movement_end frame={} duration={} input={} final_idle_ms={}",
                    frame,
                    frame.saturating_sub(profile.second_start_frame),
                    describe_hub_movement_mask(profile.second_input_mask),
                    HUB_POSITION_FINAL_IDLE_DURATION.as_millis()
                ));
                return HubPositionProfileAction::LogCheckpoint;
            }
        }
        HubPositionProfilePhase::FinalIdle => {
            sample_hub_position_candidates(profile, HubPositionSampleBucket::IdleAfter, frame);
            if profile
                .final_idle_started_at
                .is_some_and(|started_at| started_at.elapsed() >= HUB_POSITION_FINAL_IDLE_DURATION)
            {
                profile.phase = HubPositionProfilePhase::Complete;
                return HubPositionProfileAction::Finalize;
            }
        }
        HubPositionProfilePhase::Complete => {}
    }

    HubPositionProfileAction::None
}

pub(crate) unsafe fn refresh_hub_position_candidates(profile: &mut HubPositionProfile, frame: u64) {
    if frame.saturating_sub(profile.last_sample_frame) < HUB_POSITION_PROFILE_POLL_INTERVAL_FRAMES {
        return;
    }
    profile.last_sample_frame = frame;
    let mut read_cache = HubPositionReadCache::default();
    for candidate in &mut profile.candidates {
        if let Some(value) =
            read_hub_position_scalar_cached(&mut read_cache, candidate.encoding, candidate.address)
        {
            candidate.value = value;
        } else {
            candidate.invalid_samples = candidate.invalid_samples.saturating_add(1);
        }
    }
}

pub(crate) unsafe fn sample_hub_position_candidates(
    profile: &mut HubPositionProfile,
    bucket: HubPositionSampleBucket,
    frame: u64,
) {
    if frame.saturating_sub(profile.last_sample_frame) < HUB_POSITION_PROFILE_POLL_INTERVAL_FRAMES {
        return;
    }
    profile.last_sample_frame = frame;

    let mut read_cache = HubPositionReadCache::default();
    for candidate in &mut profile.candidates {
        let Some(value) =
            read_hub_position_scalar_cached(&mut read_cache, candidate.encoding, candidate.address)
        else {
            candidate.invalid_samples = candidate.invalid_samples.saturating_add(1);
            continue;
        };

        let delta = value - candidate.value;
        let absolute = delta.abs();
        match bucket {
            HubPositionSampleBucket::IdleBefore => {
                candidate.idle_before_abs += absolute;
            }
            HubPositionSampleBucket::SecondMovement => {
                candidate.second_net += delta;
                candidate.second_abs += absolute;
            }
            HubPositionSampleBucket::IdleAfter => {
                candidate.idle_after_abs += absolute;
            }
        }
        candidate.value = value;
    }
}

pub(crate) fn hub_vector_magnitude(values: [f32; 3]) -> f32 {
    (values[0] * values[0] + values[1] * values[1] + values[2] * values[2]).sqrt()
}

pub(crate) fn score_hub_position_vectors(
    candidates: &[HubTrackedScalar],
) -> Vec<HubPositionVectorScore> {
    let by_address = candidates
        .iter()
        .map(|candidate| ((candidate.encoding, candidate.address), candidate))
        .collect::<HashMap<_, _>>();
    let mut scores = Vec::new();

    for first in candidates {
        let Some(second) = by_address.get(&(first.encoding, first.address.saturating_add(4)))
        else {
            continue;
        };
        let Some(third) = by_address.get(&(first.encoding, first.address.saturating_add(8))) else {
            continue;
        };
        let components = [first, *second, *third];
        let first_net = components.map(|candidate| candidate.first_net);
        let second_net = components.map(|candidate| candidate.second_net);
        let values = components.map(|candidate| candidate.value);
        let first_magnitude = hub_vector_magnitude(first_net);
        let second_magnitude = hub_vector_magnitude(second_net);
        if first_magnitude <= 0.01 || second_magnitude <= 0.01 {
            continue;
        }

        let first_absolute = components
            .iter()
            .map(|candidate| candidate.first_abs)
            .sum::<f32>();
        let second_absolute = components
            .iter()
            .map(|candidate| candidate.second_abs)
            .sum::<f32>();
        let idle_abs = components
            .iter()
            .map(|candidate| candidate.idle_before_abs + candidate.idle_after_abs)
            .sum::<f32>();
        let invalid_samples = components
            .iter()
            .map(|candidate| candidate.invalid_samples)
            .sum::<u32>();
        let first_coherence = (first_magnitude / first_absolute.max(0.0001)).min(1.0);
        let second_coherence = (second_magnitude / second_absolute.max(0.0001)).min(1.0);
        let dot = first_net[0] * second_net[0]
            + first_net[1] * second_net[1]
            + first_net[2] * second_net[2];
        let cosine = (dot.abs() / (first_magnitude * second_magnitude).max(0.0001)).min(1.0);
        let orthogonality = 1.0 - cosine;
        let balance = first_magnitude.min(second_magnitude)
            / first_magnitude.max(second_magnitude).max(0.0001);
        let signal = (first_magnitude * second_magnitude).sqrt();
        if orthogonality < 0.5
            || first_coherence < 0.75
            || second_coherence < 0.75
            || invalid_samples != 0
            || idle_abs > signal * 0.25 + 0.1
        {
            continue;
        }
        let directional_quality = (0.02 + 0.98 * orthogonality * orthogonality) * balance * balance;
        let score = signal * first_coherence * second_coherence * directional_quality
            / (1.0 + idle_abs * 2.0 + invalid_samples as f32 * 0.02);

        scores.push(HubPositionVectorScore {
            encoding: first.encoding,
            start_address: first.address,
            values,
            first_net,
            second_net,
            first_magnitude,
            second_magnitude,
            first_coherence,
            second_coherence,
            idle_abs,
            orthogonality,
            score,
        });
    }

    scores.sort_by(|left, right| {
        right
            .score
            .partial_cmp(&left.score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    scores
}

#[allow(dead_code)]
pub(crate) unsafe fn poll_hub_position_watch_legacy(frame: u64) {
    let pending_compare = HUB_POSITION_PROBE_PENDING_COMPARE.load(Ordering::SeqCst);
    if pending_compare != 0 && frame >= pending_compare {
        HUB_POSITION_PROBE_PENDING_COMPARE.store(0, Ordering::SeqCst);
        let baseline = hub_position_probe_baseline()
            .lock()
            .ok()
            .and_then(|guard| guard.clone());
        if let Some(baseline) = baseline {
            let current = capture_hub_position_samples();
            log_hub_position_differences(frame, &baseline, &current);
        }
    }

    let addresses = hub_position_watched_addresses()
        .lock()
        .ok()
        .map(|guard| guard.clone())
        .unwrap_or_default();
    if addresses.is_empty() {
        return;
    }

    log_line(&format!(
        "hub_position_auto_tick frame={} tracked={}",
        frame,
        addresses.len()
    ));

    let mut last_snapshot = match hub_position_watch_last_snapshot().lock() {
        Ok(guard) => guard,
        Err(_) => return,
    };

    for address in addresses.iter().take(8) {
        let Some(values) = read_f32_triple_at(*address) else {
            continue;
        };
        match last_snapshot.get(address) {
            Some(previous) => {
                let delta = (values[0] - previous[0]).abs()
                    + (values[1] - previous[1]).abs()
                    + (values[2] - previous[2]).abs();
                if delta > 0.01 {
                    log_line(&format!(
                        "hub_position_auto frame={} address=0x{:X} prev=({:.4},{:.4},{:.4}) now=({:.4},{:.4},{:.4}) delta={:.4}",
                        frame,
                        address,
                        previous[0], previous[1], previous[2],
                        values[0], values[1], values[2],
                        delta
                    ));
                }
            }
            None => {
                log_line(&format!(
                    "hub_position_auto frame={} address=0x{:X} now=({:.4},{:.4},{:.4})",
                    frame, address, values[0], values[1], values[2]
                ));
            }
        }
        last_snapshot.insert(*address, values);
    }
}

pub(crate) fn town_record_copy_at(
    buffer: &[u8],
    coordinate_offset: usize,
    candidates: &[usize],
    records: &[TownRuntimeRecord],
) -> Option<usize> {
    if coordinate_offset < 12 {
        return None;
    }
    let id = i32::from_le_bytes(
        buffer[coordinate_offset - 12..coordinate_offset - 8]
            .try_into()
            .ok()?,
    );
    let character_id = i32::from_le_bytes(
        buffer[coordinate_offset - 8..coordinate_offset - 4]
            .try_into()
            .ok()?,
    );
    let level = i32::from_le_bytes(
        buffer[coordinate_offset - 4..coordinate_offset]
            .try_into()
            .ok()?,
    );
    candidates.iter().copied().find(|index| {
        records.get(*index).is_some_and(|record| {
            record.id == id && record.character_id == character_id && record.level == level
        })
    })
}

pub(crate) fn game_text_range(module: usize) -> std::ops::Range<usize> {
    module.saturating_add(GAME_TEXT_RVA_START)..module.saturating_add(GAME_TEXT_RVA_END)
}

pub(crate) fn game_rdata_range(module: usize) -> std::ops::Range<usize> {
    module.saturating_add(GAME_RDATA_RVA_START)..module.saturating_add(GAME_RDATA_RVA_END)
}

pub(crate) unsafe fn is_probable_game_vtable(address: usize, module: usize) -> bool {
    if address & 7 != 0 || !game_rdata_range(module).contains(&address) {
        return false;
    }

    let text = game_text_range(module);
    (0..3).all(|index| {
        read_usize(address.saturating_add(index * std::mem::size_of::<usize>()))
            .is_some_and(|function| text.contains(&function))
    })
}

pub(crate) fn is_writable_hub_region_protection(protect: u32) -> bool {
    matches!(
        protect & 0xff,
        PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY
    )
}

pub(crate) unsafe fn hub_position_scan_anchors() -> Vec<usize> {
    let mut anchors = Vec::with_capacity(8);
    if let Ok(base) = module_base() {
        for offset in [
            GAME_RECORD_TABLE_PTR_OFFSET,
            STRINGLIST_TABLE_PTR_OFFSET,
            STRING_LOOKUP_BASE_PTR_OFFSET,
            STRING_LOOKUP_ID_TABLE_OFFSET,
            STRING_LOOKUP_OFFSET_TABLE_OFFSET,
        ] {
            if let Some(address) = read_usize(base.saturating_add(offset)) {
                if address >= 0x10000 {
                    anchors.push(address);
                }
            }
        }
    }
    for address in [
        TITLE_MENU_PTR.load(Ordering::SeqCst),
        MAIN_MENU_PTR.load(Ordering::SeqCst),
        SYSTEM_MENU_PTR.load(Ordering::SeqCst),
        DIALOGUE_ACTIVE_SLOT_ADDRESS.load(Ordering::SeqCst),
    ] {
        if address >= 0x10000 {
            anchors.push(address);
        }
    }
    anchors.sort_unstable();
    anchors.dedup();
    anchors
}

pub(crate) unsafe fn collect_hub_readable_regions(
    payload_allocation: usize,
) -> Vec<HubReadableRegion> {
    const MAX_ADDRESS: usize = 0x0000_8000_0000_0000;
    let mut regions = Vec::with_capacity(4_096);
    let mut address = 0usize;

    while address < MAX_ADDRESS {
        let mut mbi = MemoryBasicInformation {
            BaseAddress: ptr::null_mut(),
            AllocationBase: ptr::null_mut(),
            AllocationProtect: 0,
            PartitionId: 0,
            RegionSize: 0,
            State: 0,
            Protect: 0,
            Type: 0,
        };
        if VirtualQuery(
            address as *const c_void,
            &mut mbi,
            std::mem::size_of::<MemoryBasicInformation>(),
        ) == 0
        {
            break;
        }

        let base = mbi.BaseAddress as usize;
        let next = base
            .saturating_add(mbi.RegionSize)
            .max(address.saturating_add(0x1000));
        let allocation = mbi.AllocationBase as usize;
        if mbi.State == MEM_COMMIT
            && mbi.Type == MEM_PRIVATE
            && mbi.RegionSize >= 0x1000
            && (mbi.Protect & PAGE_NOACCESS) == 0
            && (mbi.Protect & PAGE_GUARD) == 0
            && is_writable_hub_region_protection(mbi.Protect)
            && allocation != 0
            && allocation != payload_allocation
        {
            regions.push(HubReadableRegion {
                base,
                size: mbi.RegionSize,
                allocation,
            });
        }
        address = next;
    }
    regions
}

pub(crate) fn hub_region_anchor_distance(region: HubReadableRegion, anchors: &[usize]) -> usize {
    if anchors.is_empty() {
        return region.base;
    }
    let end = region.base.saturating_add(region.size);
    anchors
        .iter()
        .map(|anchor| {
            if *anchor < region.base {
                region.base - *anchor
            } else if *anchor >= end {
                anchor.saturating_sub(end)
            } else {
                0
            }
        })
        .min()
        .unwrap_or(region.base)
}

pub(crate) fn prioritize_hub_regions(regions: &mut [HubReadableRegion], anchors: &[usize]) {
    regions.sort_unstable_by_key(|region| {
        (
            hub_region_anchor_distance(*region, anchors),
            region.allocation,
            region.base,
        )
    });
}

pub(crate) fn hub_region_segment_bounds(region_size: usize, segment: usize) -> (usize, usize) {
    let segment_size = region_size / HUB_POSITION_SCAN_SEGMENTS_PER_REGION;
    let natural_start = segment_size.saturating_mul(segment);
    let natural_end = if segment + 1 == HUB_POSITION_SCAN_SEGMENTS_PER_REGION {
        region_size
    } else {
        segment_size.saturating_mul(segment + 1)
    };
    let natural_size = natural_end.saturating_sub(natural_start);
    let window_size = natural_size.min(HUB_POSITION_SCAN_BYTES_PER_SEGMENT);
    let centered_start = natural_start.saturating_add(natural_size.saturating_sub(window_size) / 2);
    let start = centered_start.saturating_add(3) & !3usize;
    let end = natural_end.min(start.saturating_add(window_size));
    (start, end)
}

pub(crate) fn hub_scan_exclusion_for_vec<T>(values: &Vec<T>) -> Option<HubScanExclusion> {
    let bytes = values.capacity().checked_mul(std::mem::size_of::<T>())?;
    if bytes == 0 {
        return None;
    }
    let start = values.as_ptr() as usize;
    Some(HubScanExclusion {
        start,
        end: start.checked_add(bytes)?,
    })
}

pub(crate) fn hub_scan_ranges_overlap(
    left_start: usize,
    left_end: usize,
    right: HubScanExclusion,
) -> bool {
    left_start < right.end && left_end > right.start
}

pub(crate) fn hub_scan_sample_is_excluded(
    address: usize,
    len: usize,
    exclusions: &[HubScanExclusion],
) -> bool {
    let Some(end) = address.checked_add(len) else {
        return true;
    };
    exclusions
        .iter()
        .copied()
        .any(|exclusion| hub_scan_ranges_overlap(address, end, exclusion))
}

pub(crate) fn hub_reservoir_slot(offset: usize, plausible_count: usize) -> usize {
    let mut value = (offset as u64) ^ (plausible_count as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^= value >> 31;
    (value % plausible_count.max(1) as u64) as usize
}

pub(crate) fn append_uniform_hub_float_samples(
    output: &mut Vec<HubPositionSample>,
    buffer: &[u8],
    read_base: usize,
    budget: usize,
    exclusions: &[HubScanExclusion],
) {
    if budget == 0 || buffer.len() < 12 {
        return;
    }
    let read_end = read_base.saturating_add(buffer.len());
    let check_exclusions = exclusions
        .iter()
        .copied()
        .any(|exclusion| hub_scan_ranges_overlap(read_base, read_end, exclusion));
    let eligible = |offset: usize| {
        !check_exclusions
            || !hub_scan_sample_is_excluded(read_base.saturating_add(offset), 12, exclusions)
    };

    let segment_output_start = output.len();
    let mut plausible_count = 0usize;
    let mut offset = 0usize;
    while offset + 12 <= buffer.len() {
        if eligible(offset) {
            if let Some(values) = read_f32_triple(buffer, offset) {
                if is_plausible_hub_position_sample(values) {
                    plausible_count += 1;
                    let sample = HubPositionSample {
                        address: read_base + offset,
                        values,
                    };
                    let selected = output.len().saturating_sub(segment_output_start);
                    if selected < budget {
                        output.push(sample);
                    } else {
                        let slot = hub_reservoir_slot(offset, plausible_count);
                        if slot < budget {
                            output[segment_output_start + slot] = sample;
                        }
                    }
                }
            }
        }
        offset += 4;
    }
}

pub(crate) unsafe fn capture_hub_position_samples() -> Vec<HubPositionSample> {
    capture_hub_position_samples_with_exclusions(&[])
}

pub(crate) unsafe fn capture_hub_position_samples_with_exclusions(
    external_exclusions: &[HubScanExclusion],
) -> Vec<HubPositionSample> {
    let started = Instant::now();
    let payload_allocation = current_payload_allocation_base();
    let process = GetCurrentProcess();
    let stack_marker = 0u8;
    let stack_allocation = allocation_base_for_address(&stack_marker as *const u8 as usize);
    let mut samples = Vec::with_capacity(HUB_POSITION_PROBE_MAX_SAMPLES);
    let mut buffer = vec![0u8; HUB_POSITION_SCAN_BYTES_PER_SEGMENT];
    let anchors = hub_position_scan_anchors();
    let mut regions = collect_hub_readable_regions(payload_allocation);
    regions.retain(|region| region.allocation != stack_allocation);
    prioritize_hub_regions(&mut regions, &anchors);
    let total_regions = regions.len();
    let mut allocation_samples: Vec<(usize, usize)> = Vec::with_capacity(regions.len());
    let mut exclusions = Vec::with_capacity(external_exclusions.len() + 5);
    exclusions.extend_from_slice(external_exclusions);
    for exclusion in [
        hub_scan_exclusion_for_vec(&samples),
        hub_scan_exclusion_for_vec(&buffer),
        hub_scan_exclusion_for_vec(&anchors),
        hub_scan_exclusion_for_vec(&regions),
        hub_scan_exclusion_for_vec(&allocation_samples),
    ]
    .into_iter()
    .flatten()
    {
        exclusions.push(exclusion);
    }
    let mut regions_considered = 0usize;

    for (region_index, region) in regions.iter().copied().enumerate() {
        regions_considered = region_index + 1;
        if samples.len() >= HUB_POSITION_PROBE_MAX_SAMPLES {
            break;
        }
        let allocation_used = allocation_samples
            .iter()
            .find(|entry| entry.0 == region.allocation)
            .map(|entry| entry.1)
            .unwrap_or(0);
        if allocation_used >= HUB_POSITION_FLOAT_SAMPLES_PER_ALLOCATION {
            continue;
        }
        let region_budget = HUB_POSITION_FLOAT_SAMPLES_PER_REGION
            .min(HUB_POSITION_FLOAT_SAMPLES_PER_ALLOCATION - allocation_used)
            .min(HUB_POSITION_PROBE_MAX_SAMPLES - samples.len());
        let samples_before = samples.len();
        let segment_budget = region_budget.div_ceil(HUB_POSITION_SCAN_SEGMENTS_PER_REGION);

        for segment in 0..HUB_POSITION_SCAN_SEGMENTS_PER_REGION {
            if samples.len().saturating_sub(samples_before) >= region_budget {
                break;
            }
            let (segment_start, segment_end) = hub_region_segment_bounds(region.size, segment);
            if segment_end.saturating_sub(segment_start) < 12 {
                continue;
            }
            let read_size = segment_end - segment_start;
            let read_base = region.base.saturating_add(segment_start);
            let mut bytes_read = 0usize;
            if ReadProcessMemory(
                process,
                read_base as *const c_void,
                buffer.as_mut_ptr() as *mut c_void,
                read_size,
                &mut bytes_read,
            ) == 0
                || bytes_read < 12
            {
                continue;
            }
            let remaining_region =
                region_budget.saturating_sub(samples.len().saturating_sub(samples_before));
            let remaining_total = HUB_POSITION_PROBE_MAX_SAMPLES.saturating_sub(samples.len());
            append_uniform_hub_float_samples(
                &mut samples,
                &buffer[..bytes_read],
                read_base,
                segment_budget.min(remaining_region).min(remaining_total),
                &exclusions,
            );
        }

        let added = samples.len().saturating_sub(samples_before);
        if added != 0 {
            if let Some(entry) = allocation_samples
                .iter_mut()
                .find(|entry| entry.0 == region.allocation)
            {
                entry.1 = allocation_used + added;
            } else {
                allocation_samples.push((region.allocation, allocation_used + added));
            }
        }
    }

    log_line(&format!(
        "F11 hub float probe complete regions={}/{} allocations={} samples={} capped={} elapsed_ms={} sampling=uniform_reservoir segments={} exclusions={} anchors=[{}]",
        regions_considered,
        total_regions,
        allocation_samples.len(),
        samples.len(),
        samples.len() >= HUB_POSITION_PROBE_MAX_SAMPLES,
        started.elapsed().as_millis(),
        HUB_POSITION_SCAN_SEGMENTS_PER_REGION,
        exclusions.len(),
        anchors
            .iter()
            .map(|address| format!("0x{:X}", address))
            .collect::<Vec<_>>()
            .join(",")
    ));
    samples.sort_unstable_by_key(|sample| sample.address);
    samples.dedup_by_key(|sample| sample.address);
    samples
}

#[allow(dead_code)]
pub(crate) unsafe fn capture_hub_position_samples_legacy() -> Vec<HubPositionSample> {
    const MAX_ADDRESS: usize = 0x0000_8000_0000_0000;
    const MAX_CHUNK: usize = 8 * 1024 * 1024;
    let payload_allocation = current_payload_allocation_base();
    let process = GetCurrentProcess();
    let mut address = 0usize;
    let mut samples = Vec::new();
    let mut regions_scanned = 0usize;

    while address < MAX_ADDRESS && samples.len() < HUB_POSITION_PROBE_MAX_SAMPLES {
        let mut mbi = MemoryBasicInformation {
            BaseAddress: ptr::null_mut(),
            AllocationBase: ptr::null_mut(),
            AllocationProtect: 0,
            PartitionId: 0,
            RegionSize: 0,
            State: 0,
            Protect: 0,
            Type: 0,
        };
        let queried = VirtualQuery(
            address as *const c_void,
            &mut mbi,
            std::mem::size_of::<MemoryBasicInformation>(),
        );
        if queried == 0 {
            address = address.saturating_add(0x10000);
            continue;
        }

        let base = mbi.BaseAddress as usize;
        let size = mbi.RegionSize;
        let next = base
            .saturating_add(size)
            .max(address.saturating_add(0x1000));
        let protect = mbi.Protect;
        let allocation = mbi.AllocationBase as usize;
        let readable = mbi.State == MEM_COMMIT
            && mbi.Type == MEM_PRIVATE
            && size >= 0x1000
            && (protect & PAGE_NOACCESS) == 0
            && (protect & PAGE_GUARD) == 0
            && allocation != payload_allocation;

        if readable {
            let mut chunk_offset = 0usize;
            while chunk_offset < size && samples.len() < HUB_POSITION_PROBE_MAX_SAMPLES {
                let chunk_size = std::cmp::min(MAX_CHUNK, size - chunk_offset);
                let chunk_base = base.saturating_add(chunk_offset);
                let mut buffer = vec![0u8; chunk_size];
                let mut bytes_read = 0usize;
                let ok = ReadProcessMemory(
                    process,
                    chunk_base as *const c_void,
                    buffer.as_mut_ptr() as *mut c_void,
                    chunk_size,
                    &mut bytes_read,
                );
                if ok != 0 && bytes_read >= 12 {
                    buffer.truncate(bytes_read);
                    let mut offset = 0usize;
                    while offset + 12 <= buffer.len()
                        && samples.len() < HUB_POSITION_PROBE_MAX_SAMPLES
                    {
                        let Some(values) = read_f32_triple(&buffer, offset) else {
                            offset += 4;
                            continue;
                        };
                        if is_plausible_hub_position_sample(values) {
                            samples.push(HubPositionSample {
                                address: chunk_base + offset,
                                values,
                            });
                        }
                        offset += 4;
                    }
                }
                chunk_offset = chunk_offset.saturating_add(MAX_CHUNK);
            }
        }

        address = next;
        regions_scanned = regions_scanned.saturating_add(1);
        if regions_scanned % 256 == 0 {
            log_line(&format!(
                "F11 hub position probe progress regions={} samples={} address=0x{:X}",
                regions_scanned,
                samples.len(),
                address
            ));
        }
    }

    log_line(&format!(
        "F11 hub float probe complete regions={} samples={} address=0x{:X} capped={}",
        regions_scanned,
        samples.len(),
        address,
        samples.len() >= HUB_POSITION_PROBE_MAX_SAMPLES
    ));
    samples
}

#[allow(dead_code)]
pub(crate) unsafe fn capture_hub_integer_position_samples_legacy() -> Vec<HubIntegerPositionSample>
{
    const MAX_ADDRESS: usize = 0x0000_8000_0000_0000;
    const MAX_CHUNK: usize = 8 * 1024 * 1024;
    let payload_allocation = current_payload_allocation_base();
    let process = GetCurrentProcess();
    let mut address = 0usize;
    let mut samples = Vec::new();
    let mut regions_scanned = 0usize;

    while address < MAX_ADDRESS && samples.len() < HUB_POSITION_INTEGER_PROBE_MAX_SAMPLES {
        let mut mbi = MemoryBasicInformation {
            BaseAddress: ptr::null_mut(),
            AllocationBase: ptr::null_mut(),
            AllocationProtect: 0,
            PartitionId: 0,
            RegionSize: 0,
            State: 0,
            Protect: 0,
            Type: 0,
        };
        let queried = VirtualQuery(
            address as *const c_void,
            &mut mbi,
            std::mem::size_of::<MemoryBasicInformation>(),
        );
        if queried == 0 {
            address = address.saturating_add(0x10000);
            continue;
        }

        let base = mbi.BaseAddress as usize;
        let size = mbi.RegionSize;
        let next = base
            .saturating_add(size)
            .max(address.saturating_add(0x1000));
        let protect = mbi.Protect;
        let allocation = mbi.AllocationBase as usize;
        let readable = mbi.State == MEM_COMMIT
            && mbi.Type == MEM_PRIVATE
            && size >= 0x1000
            && (protect & PAGE_NOACCESS) == 0
            && (protect & PAGE_GUARD) == 0
            && allocation != payload_allocation;

        if readable {
            let mut chunk_offset = 0usize;
            while chunk_offset < size && samples.len() < HUB_POSITION_INTEGER_PROBE_MAX_SAMPLES {
                let chunk_size = std::cmp::min(MAX_CHUNK, size - chunk_offset);
                let chunk_base = base.saturating_add(chunk_offset);
                let mut buffer = vec![0u8; chunk_size];
                let mut bytes_read = 0usize;
                let ok = ReadProcessMemory(
                    process,
                    chunk_base as *const c_void,
                    buffer.as_mut_ptr() as *mut c_void,
                    chunk_size,
                    &mut bytes_read,
                );
                if ok != 0 && bytes_read >= 12 {
                    buffer.truncate(bytes_read);
                    let mut offset = 0usize;
                    while offset + 12 <= buffer.len()
                        && samples.len() < HUB_POSITION_INTEGER_PROBE_MAX_SAMPLES
                    {
                        let Some(values) = read_i32_triple(&buffer, offset) else {
                            offset += 4;
                            continue;
                        };
                        if is_plausible_hub_integer_position_sample(values) {
                            samples.push(HubIntegerPositionSample {
                                address: chunk_base + offset,
                                values,
                            });
                        }
                        offset += 4;
                    }
                }
                chunk_offset = chunk_offset.saturating_add(MAX_CHUNK);
            }
        }

        address = next;
        regions_scanned = regions_scanned.saturating_add(1);
        if regions_scanned % 256 == 0 {
            log_line(&format!(
                "F11 hub integer probe progress regions={} samples={} address=0x{:X}",
                regions_scanned,
                samples.len(),
                address
            ));
        }
    }

    log_line(&format!(
        "F11 hub integer probe complete regions={} samples={} address=0x{:X} capped={}",
        regions_scanned,
        samples.len(),
        address,
        samples.len() >= HUB_POSITION_INTEGER_PROBE_MAX_SAMPLES
    ));
    samples
}

pub(crate) unsafe fn log_hub_position_differences(
    frame: u64,
    baseline: &[HubPositionSample],
    current: &[HubPositionSample],
) {
    let mut baseline_map = std::collections::HashMap::new();
    for sample in baseline {
        baseline_map.insert(sample.address, sample.values);
    }

    let mut diffs: Vec<(usize, [f32; 3], [f32; 3], f32)> = Vec::new();
    for sample in current {
        if let Some(previous) = baseline_map.get(&sample.address) {
            let delta = (sample.values[0] - previous[0]).abs()
                + (sample.values[1] - previous[1]).abs()
                + (sample.values[2] - previous[2]).abs();
            if delta > 0.01 {
                diffs.push((sample.address, *previous, sample.values, delta));
            }
        }
    }

    diffs.sort_by(|left, right| left.0.cmp(&right.0));
    let mut clusters = cluster_hub_position_differences(&diffs);
    clusters.sort_by(|left, right| {
        right
            .total_delta
            .partial_cmp(&left.total_delta)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| right.samples.len().cmp(&left.samples.len()))
    });

    if let Some(best_cluster) = clusters.first() {
        if let Ok(mut watched) = hub_position_watched_addresses().lock() {
            watched.clear();
            watched.extend(best_cluster.samples.iter().map(|entry| entry.0).take(8));
        }
    }

    log_line(&format!(
        "F11 hub position probe frame={} baseline={} current={} shared={} moved={} clusters={}",
        frame,
        baseline.len(),
        current.len(),
        baseline_map.len(),
        diffs.len(),
        clusters.len()
    ));

    for (index, cluster) in clusters.iter().take(6).enumerate() {
        let sample_text = cluster
            .samples
            .iter()
            .take(5)
            .map(|(address, previous, values, delta)| {
                format!(
                    "0x{:X}:{:.3}->{:.3}({:.3})",
                    address, previous[0], values[0], delta
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        log_line(&format!(
            "hub_position_cluster rank={} start=0x{:X} end=0x{:X} count={} total_delta={:.4} samples=[{}]",
            index + 1,
            cluster.start_address,
            cluster.end_address,
            cluster.samples.len(),
            cluster.total_delta,
            sample_text
        ));
    }

    for (index, (address, previous, values, delta)) in diffs.into_iter().take(24).enumerate() {
        log_line(&format!(
            "hub_position_candidate rank={} address=0x{:X} prev=({:.4},{:.4},{:.4}) now=({:.4},{:.4},{:.4}) delta={:.4}",
            index + 1,
            address,
            previous[0], previous[1], previous[2],
            values[0], values[1], values[2],
            delta
        ));
    }
}

pub(crate) fn cluster_hub_position_differences(
    diffs: &[(usize, [f32; 3], [f32; 3], f32)],
) -> Vec<HubPositionCluster> {
    const MAX_GAP: usize = 0x20;
    let mut clusters: Vec<HubPositionCluster> = Vec::new();
    let mut current: Option<HubPositionCluster> = None;

    for (address, previous, values, delta) in diffs.iter().copied() {
        let should_extend = current
            .as_ref()
            .map(|cluster| address <= cluster.end_address.saturating_add(MAX_GAP))
            .unwrap_or(false);

        if !should_extend {
            if let Some(cluster) = current.take() {
                clusters.push(cluster);
            }
            current = Some(HubPositionCluster {
                start_address: address,
                end_address: address,
                samples: vec![(address, previous, values, delta)],
                total_delta: delta,
            });
            continue;
        }

        let cluster = current.as_mut().expect("cluster must exist");
        cluster.end_address = address;
        cluster.total_delta += delta;
        cluster.samples.push((address, previous, values, delta));
    }

    if let Some(cluster) = current {
        clusters.push(cluster);
    }

    clusters
}

pub(crate) unsafe fn read_f32_triple_at(address: usize) -> Option<[f32; 3]> {
    if address < 0x10000 || !is_readable_range(address, 12) {
        return None;
    }

    let bytes = std::slice::from_raw_parts(address as *const u8, 12);
    Some([
        f32::from_le_bytes(bytes[0..4].try_into().ok()?),
        f32::from_le_bytes(bytes[4..8].try_into().ok()?),
        f32::from_le_bytes(bytes[8..12].try_into().ok()?),
    ])
}

pub(crate) unsafe fn read_f32_scalar_at(address: usize) -> Option<f32> {
    if address < 0x10000 || !is_readable_range(address, std::mem::size_of::<f32>()) {
        return None;
    }
    Some(ptr::read_unaligned(address as *const f32))
}

pub(crate) unsafe fn read_hub_position_scalar_cached(
    read_cache: &mut HubPositionReadCache,
    encoding: HubPositionScalarEncoding,
    address: usize,
) -> Option<f32> {
    let read_len = std::mem::size_of::<f32>();
    let read_end = address.checked_add(read_len)?;
    if address < 0x10000 {
        return None;
    }

    if !read_cache.initialized
        || address < read_cache.region_start
        || read_end > read_cache.region_end
    {
        let mut mbi = MemoryBasicInformation {
            BaseAddress: ptr::null_mut(),
            AllocationBase: ptr::null_mut(),
            AllocationProtect: 0,
            PartitionId: 0,
            RegionSize: 0,
            State: 0,
            Protect: 0,
            Type: 0,
        };
        let queried = VirtualQuery(
            address as *const c_void,
            &mut mbi,
            std::mem::size_of::<MemoryBasicInformation>(),
        );
        if queried == 0 || mbi.RegionSize == 0 {
            read_cache.initialized = false;
            return None;
        }

        let region_start = mbi.BaseAddress as usize;
        let region_end = region_start.checked_add(mbi.RegionSize)?;
        read_cache.initialized = true;
        read_cache.region_start = region_start;
        read_cache.region_end = region_end;
        read_cache.readable = mbi.State == MEM_COMMIT
            && (mbi.Protect & PAGE_NOACCESS) == 0
            && (mbi.Protect & PAGE_GUARD) == 0;
    }

    if !read_cache.readable || address < read_cache.region_start || read_end > read_cache.region_end
    {
        return None;
    }

    match encoding {
        HubPositionScalarEncoding::Float32 => {
            let value = ptr::read_unaligned(address as *const f32);
            is_plausible_hub_position_scalar(value).then_some(value)
        }
        HubPositionScalarEncoding::Int32 => {
            let value = ptr::read_unaligned(address as *const i32);
            (-HUB_POSITION_INTEGER_PROBE_MAX_ABS_VALUE..=HUB_POSITION_INTEGER_PROBE_MAX_ABS_VALUE)
                .contains(&value)
                .then_some(value as f32)
        }
    }
}

pub(crate) fn read_f32_triple(buffer: &[u8], offset: usize) -> Option<[f32; 3]> {
    let end = offset.checked_add(12)?;
    if end > buffer.len() {
        return None;
    }
    let a = f32::from_le_bytes(buffer[offset..offset + 4].try_into().ok()?);
    let b = f32::from_le_bytes(buffer[offset + 4..offset + 8].try_into().ok()?);
    let c = f32::from_le_bytes(buffer[offset + 8..offset + 12].try_into().ok()?);
    Some([a, b, c])
}

pub(crate) fn read_i32_triple(buffer: &[u8], offset: usize) -> Option<[i32; 3]> {
    let end = offset.checked_add(12)?;
    if end > buffer.len() {
        return None;
    }
    let a = i32::from_le_bytes(buffer[offset..offset + 4].try_into().ok()?);
    let b = i32::from_le_bytes(buffer[offset + 4..offset + 8].try_into().ok()?);
    let c = i32::from_le_bytes(buffer[offset + 8..offset + 12].try_into().ok()?);
    Some([a, b, c])
}

pub(crate) fn is_plausible_hub_position_sample(values: [f32; 3]) -> bool {
    values.iter().all(|value| value.is_finite())
        && values.iter().filter(|value| value.abs() >= 1.0).count() >= 2
        && values
            .iter()
            .all(|value| value.abs() < HUB_POSITION_PROBE_MAX_ABS_VALUE)
        && !(values[0] == values[1] && values[1] == values[2])
}

pub(crate) fn is_plausible_hub_position_scalar(value: f32) -> bool {
    value.is_finite() && value.abs() < HUB_POSITION_PROBE_MAX_ABS_VALUE
}

pub(crate) fn is_plausible_hub_integer_position_sample(values: [i32; 3]) -> bool {
    values.iter().all(|value| {
        (-HUB_POSITION_INTEGER_PROBE_MAX_ABS_VALUE..=HUB_POSITION_INTEGER_PROBE_MAX_ABS_VALUE)
            .contains(value)
    }) && values.iter().filter(|value| value.abs() >= 10).count() >= 2
        && !(values[0] == values[1] && values[1] == values[2])
}

pub(crate) fn ascii_runs_with_offsets(
    buffer: &[u8],
    min_len: usize,
    max_len: usize,
) -> Vec<(usize, String)> {
    let mut runs = Vec::new();
    let mut i = 0usize;
    while i < buffer.len() {
        while i < buffer.len() && !is_printable_ascii(buffer[i]) {
            i += 1;
        }
        let start = i;
        let mut text = String::new();
        while i < buffer.len() && is_printable_ascii(buffer[i]) && text.len() < max_len {
            text.push(buffer[i] as char);
            i += 1;
        }
        if text.len() >= min_len {
            runs.push((start, text));
        }
        while i < buffer.len() && is_printable_ascii(buffer[i]) {
            i += 1;
        }
    }
    runs
}

pub(crate) unsafe fn current_payload_allocation_base() -> usize {
    allocation_base_for_address(D5AccessibilityInit as *const () as usize)
}

pub(crate) unsafe fn allocation_base_for_address(address: usize) -> usize {
    if address < 0x10000 {
        return 0;
    }
    let mut mbi = MemoryBasicInformation {
        BaseAddress: ptr::null_mut(),
        AllocationBase: ptr::null_mut(),
        AllocationProtect: 0,
        PartitionId: 0,
        RegionSize: 0,
        State: 0,
        Protect: 0,
        Type: 0,
    };
    let queried = VirtualQuery(
        address as *const c_void,
        &mut mbi,
        std::mem::size_of::<MemoryBasicInformation>(),
    );
    if queried == 0 {
        0
    } else {
        mbi.AllocationBase as usize
    }
}

pub(crate) fn start_string_trace(frame: u64) {
    let until = frame.saturating_add(STRING_TRACE_FRAMES);
    let battle_until = frame.saturating_add(BATTLE_UI_TRACE_FRAMES);
    STRING_TRACE_UNTIL_FRAME.store(until, Ordering::SeqCst);
    BATTLE_UI_TRACE_UNTIL_FRAME.store(battle_until, Ordering::SeqCst);
    log_line(&format!(
        "F9 trace started frame={} string_until={} battle_until={} string_frames={} battle_frames={}",
        frame, until, battle_until, STRING_TRACE_FRAMES, BATTLE_UI_TRACE_FRAMES
    ));
    unsafe {
        log_runtime_string_table_summary("F9 string trace");
        if !TABLE_DUMPED.swap(true, Ordering::SeqCst) {
            log_line("F9 requested one-time runtime table dump");
            dump_runtime_tables();
        }
        capture_strategy_assembly_control_ancestry(frame, "F9");
        capture_strategy_assembly_standalone_senator_probe(frame, "F9");
        capture_strategy_assembly_room_map_probe(frame, "F9");
        capture_status_page_input_snapshot(frame, "F9");
        capture_facility_inner_ui_input_snapshot(frame, "F9");
        if let Ok(mut snapshot) = battle_ui_memory_last().lock() {
            *snapshot = None;
        }
        if let Ok(mut snapshot) = battle_probe_last().lock() {
            *snapshot = None;
        }
        if let Ok(mut snapshot) = battle_forecast_probe_last().lock() {
            *snapshot = None;
        }
        if let Ok(mut snapshot) = battle_hud_probe_last().lock() {
            *snapshot = None;
        }
        if let Ok(mut seen) = BATTLE_DRAW_TEXT_SEEN
            .get_or_init(|| Mutex::new(HashSet::new()))
            .lock()
        {
            seen.clear();
        }
        BATTLE_BONUS_TABLE_PROBE_HASH.store(0, Ordering::SeqCst);
        BATTLE_BONUS_PROGRESS_PROBE_HASH.store(0, Ordering::SeqCst);
        capture_battle_ui_input_snapshot(frame, "F9");
    }
    let spoken = speak("Disgaea 5 diagnostics started", true);
    log_line(&format!("F9 string-trace speech returned {}", spoken));
}

pub(crate) fn string_trace_active() -> bool {
    let frame = PRESENT_FRAMES.load(Ordering::SeqCst);
    let until = STRING_TRACE_UNTIL_FRAME.load(Ordering::SeqCst);
    until != 0 && frame <= until
}
