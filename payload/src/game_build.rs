//! Checks that the installed game is the supported version.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GameBuild {
    pub(crate) timestamp: u32,
    pub(crate) image_size: u32,
}

pub(crate) const SUPPORTED_BUILD: GameBuild = GameBuild {
    timestamp: 0x5C4E_7571,
    image_size: 0x0808_F000,
};

/// Enough of the image to contain the DOS and PE headers.
pub(crate) const HEADER_LEN: usize = 0x1000;

struct HookSignature {
    name: &'static str,
    offset: usize,
    bytes: &'static [u8],
}

#[rustfmt::skip]
const HOOK_SIGNATURES: &[HookSignature] = &[
    HookSignature { name: "text widget", offset: crate::TEXT_WIDGET_OFFSET, bytes: &[0x48, 0x89, 0x5C, 0x24, 0x10, 0x48, 0x89, 0x74, 0x24, 0x18, 0x48, 0x89, 0x7C, 0x24, 0x20] },
    HookSignature { name: "text assignment", offset: crate::TEXT_ASSIGN_OFFSET, bytes: &[0x48, 0x89, 0x5C, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10, 0x57, 0x48, 0x83, 0xEC, 0x20] },
    HookSignature { name: "draw text", offset: crate::DRAW_TEXT_OFFSET, bytes: &[0x48, 0x89, 0x5C, 0x24, 0x10, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57] },
    HookSignature { name: "text queue", offset: crate::TEXT_QUEUE_OFFSET, bytes: &[0x48, 0x89, 0x5C, 0x24, 0x08, 0x48, 0x89, 0x6C, 0x24, 0x10, 0x48, 0x89, 0x74, 0x24, 0x18, 0x48, 0x89, 0x7C, 0x24, 0x20] },
    HookSignature { name: "notice enqueue", offset: crate::NOTICE_ENQUEUE_OFFSET, bytes: &[0x48, 0x89, 0x5C, 0x24, 0x08, 0x57, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x8B, 0x02, 0x48, 0x8B, 0xFA] },
    HookSignature { name: "notification entry constructor", offset: crate::NOTIFICATION_ENTRY_CONSTRUCTOR_OFFSET, bytes: &[0x40, 0x53, 0x48, 0x83, 0xEC, 0x20, 0x48, 0x8B, 0xD9, 0x89, 0x51, 0x0C, 0x33, 0xC9] },
    HookSignature { name: "string bridge", offset: crate::STRING_BRIDGE_OFFSET, bytes: &[0x48, 0x89, 0x5C, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10, 0x57, 0x48, 0x83, 0xEC, 0x60] },
    HookSignature { name: "string ID selector", offset: crate::STRING_ID_SELECT_OFFSET, bytes: &[0x48, 0x89, 0x5C, 0x24, 0x10, 0x48, 0x89, 0x6C, 0x24, 0x18, 0x48, 0x89, 0x74, 0x24, 0x20] },
    HookSignature { name: "menu add", offset: crate::MENU_ADD_OFFSET, bytes: &[0x48, 0x89, 0x5C, 0x24, 0x10, 0x48, 0x89, 0x6C, 0x24, 0x18, 0x48, 0x89, 0x74, 0x24, 0x20] },
    HookSignature { name: "system menu build", offset: crate::SYSTEM_MENU_BUILD_OFFSET, bytes: &[0x4C, 0x8B, 0xDC, 0x49, 0x89, 0x5B, 0x10, 0x49, 0x89, 0x6B, 0x18, 0x56, 0x57, 0x41, 0x54] },
    HookSignature { name: "hub activation", offset: crate::HUB_ACTIVATE_OFFSET, bytes: &[0x40, 0x55, 0x56, 0x57, 0x41, 0x56, 0x48, 0x83, 0xEC, 0x38, 0x4C, 0x8B, 0xB1, 0x40, 0x02, 0x00, 0x00] },
    HookSignature { name: "string render", offset: crate::STRING_RENDER_OFFSET, bytes: &[0x40, 0x55, 0x53, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48, 0x8D, 0xAC, 0x24, 0x28, 0xF5, 0xFF, 0xFF] },
    HookSignature { name: "hub free walk", offset: crate::HUB_FREE_WALK_OFFSET, bytes: &[0x48, 0x8B, 0xC4, 0x55, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56, 0x41, 0x57, 0x48, 0x8D, 0x6C, 0x24, 0x90] },
    HookSignature { name: "hub touch", offset: crate::HUB_TOUCH_OFFSET, bytes: &[0x48, 0x8B, 0xC4, 0x56, 0x41, 0x54, 0x48, 0x81, 0xEC, 0xD8, 0x00, 0x00, 0x00, 0x48, 0x89, 0x58, 0x08] },
    HookSignature { name: "shop UI build", offset: crate::SHOP_UI_BUILD_OFFSET, bytes: &[0x48, 0x89, 0x4C, 0x24, 0x08, 0x53, 0x55, 0x56, 0x57, 0x41, 0x54, 0x41, 0x55, 0x41, 0x56] },
    HookSignature { name: "recruiter UI help", offset: crate::RECRUITER_UI_HELP_OFFSET, bytes: &[0x48, 0x89, 0x5C, 0x24, 0x08, 0x48, 0x89, 0x74, 0x24, 0x10, 0x57, 0x48, 0x81, 0xEC, 0x30, 0x01, 0x00, 0x00] },
];

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let field = bytes.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_le_bytes(field.try_into().ok()?))
}

pub(crate) fn identify(header: &[u8]) -> Option<GameBuild> {
    if header.get(..2)? != b"MZ" {
        return None;
    }
    let pe = read_u32(header, 0x3C)? as usize;
    if header.get(pe..pe.checked_add(4)?)? != b"PE\0\0" {
        return None;
    }
    Some(GameBuild {
        timestamp: read_u32(header, pe + 8)?,
        image_size: read_u32(header, pe + 0x18 + 0x38)?,
    })
}

/// Rejects a hook target whose original bytes are not the ones expected.
/// Targets without an entry are verified by their own installers.
///
/// # Safety
/// `target` must be readable for the length of its signature.
pub(crate) unsafe fn verify_hook_target(base: usize, target: *mut u8) -> Result<(), String> {
    match HOOK_SIGNATURES
        .iter()
        .find(|signature| base.checked_add(signature.offset) == Some(target as usize))
    {
        Some(signature) => {
            crate::verify_inline_hook_prefix(signature.name, target, signature.bytes)
        }
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn header(timestamp: u32, image_size: u32) -> Vec<u8> {
        let mut bytes = vec![0u8; 0x400];
        bytes[..2].copy_from_slice(b"MZ");
        bytes[0x3C..0x40].copy_from_slice(&0x100u32.to_le_bytes());
        bytes[0x100..0x104].copy_from_slice(b"PE\0\0");
        bytes[0x108..0x10C].copy_from_slice(&timestamp.to_le_bytes());
        bytes[0x150..0x154].copy_from_slice(&image_size.to_le_bytes());
        bytes
    }

    #[test]
    fn recognizes_only_the_supported_build() {
        let supported = header(SUPPORTED_BUILD.timestamp, SUPPORTED_BUILD.image_size);
        assert_eq!(identify(&supported), Some(SUPPORTED_BUILD));
        for other in [
            header(SUPPORTED_BUILD.timestamp + 1, SUPPORTED_BUILD.image_size),
            header(SUPPORTED_BUILD.timestamp, SUPPORTED_BUILD.image_size + 1),
        ] {
            assert_ne!(identify(&other), Some(SUPPORTED_BUILD));
        }
    }

    #[test]
    fn malformed_headers_are_not_identified() {
        assert_eq!(identify(&[]), None);
        assert_eq!(identify(&[0; 0x400]), None);
        let mut bad_offset = header(1, 2);
        bad_offset[0x3C..0x40].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(identify(&bad_offset), None);
        assert_eq!(identify(&header(1, 2)[..0x120]), None);
    }

    #[test]
    fn hook_target_must_match_its_signature() {
        let signature = &HOOK_SIGNATURES[0];
        let mut code = signature.bytes.to_vec();
        let target = code.as_mut_ptr();
        let base = (target as usize).wrapping_sub(signature.offset);
        unsafe {
            assert!(verify_hook_target(base, target).is_ok());
            *target = 0xFF;
            assert!(verify_hook_target(base, target).is_err());
        }
    }

    #[test]
    fn supported_build_matches_the_installed_game() {
        let Ok(image) = std::fs::read(crate::game_text::game_dir().join("disgaea5.exe")) else {
            eprintln!("skipped: the game is not installed");
            return;
        };
        assert_eq!(identify(&image[..HEADER_LEN]), Some(SUPPORTED_BUILD));
        for signature in HOOK_SIGNATURES {
            let start = signature.offset - 0x1000 + 0x400;
            assert_eq!(
                &image[start..start + signature.bytes.len()],
                signature.bytes,
                "{}",
                signature.name
            );
        }
    }
}
