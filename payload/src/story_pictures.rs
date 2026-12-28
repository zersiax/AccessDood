//! Story passages the game shows as pictures of text: the narration that opens
//! and closes chapters. The words are kept here and read page by page as the
//! scene shows them. The pictures differ per language; these are the English
//! ones.

use super::*;

const SCENE_OBJECTS_OFFSET: usize = 0x01CC_93B0;
const SCENE_OBJECT_COUNT: usize = 512;
const SCENE_OBJECT_STRIDE: usize = 0x3E0;
const OBJECT_DRAWN_OFFSET: usize = 0x1D0;
const OBJECT_LOADING_OFFSET: usize = 0x1E4;
const OBJECT_LOADING_PAGE_OFFSET: usize = 0x1EC;
const OBJECT_PICTURE_OFFSET: usize = 0x2A0;
const OBJECT_PAGE_OFFSET: usize = 0x2AC;
const POLL_FRAMES: u64 = 4;
const ENGLISH: usize = 1;
/// A slow estimate of how long a screen reader needs, at 60 frames a second.
const FRAMES_PER_LETTER: u64 = 4;

struct Page {
    picture: u32,
    page: i32,
    /// An actor reads this page aloud, so F6 applies to it.
    voiced: bool,
    text: &'static str,
}

const fn narrated(picture: u32, page: i32, text: &'static str) -> Page {
    Page {
        picture,
        page,
        voiced: true,
        text,
    }
}

const fn silent(picture: u32, page: i32, text: &'static str) -> Page {
    Page {
        picture,
        page,
        voiced: false,
        text,
    }
}

#[rustfmt::skip]
static PAGES: &[Page] = &[
    silent(9239, 1, "One second ago..."),

    narrated(9400, 1, "A Netherworld crisis of extinction-level proportions was perpetrated by the Demon Emperor, Void Dark—"),
    narrated(9400, 2, "The historians of later generations look back in puzzlement at this historical event, the largest Netherworld war, which erupted and expanded in a flash, and ended in just one night."),
    narrated(9400, 3, "Some call it the War with No Victor, while others call it the War with No Hero. The truth of this event remains a mystery to this day..."),

    narrated(9401, 1, "According to historians, Void Dark had taken over or destroyed over 30% of the entire Netherworlds."),
    narrated(9401, 2, "If Furious God, Anguish Illusion, Miserable Corpse, or any of the other Netherworlds that were hanging on by a thread had fallen, over half of the entire Netherworlds would have been under his control."),
    narrated(9401, 3, "On the other hand, Roaring Rampant, Brutall Beast, Dragon Fang, and the other giant Netherworlds hadn't yet fallen..."),
    narrated(9401, 4, "Those who were expecting the giant Netherworlds to offer resistance against the Demon Emperor finally saw a ray of hope..."),
    silent(9401, 10, "Episode 1: Prelude to Vengeance. End."),

    narrated(9402, 1, "According to historians, Demon Emperor Void Dark advanced and spread his forces like hellfire fanning its flames."),
    narrated(9402, 2, "Merciless and chaotic, later historians described this advance as a disgusting epidemic of violence and death."),
    narrated(9402, 3, "While everyone's hopes began crumbling, no one was aware of the beacon of rebellion that was lit in Spirit Interment..."),
    silent(9402, 10, "Episode 2: Demon General. End."),

    narrated(9403, 1, "According to historians, many quickly gave up when confronted with Demon Emperor Void Dark's ultimatum, and numerous Netherworlds surrendered before any blood was shed."),
    narrated(9403, 2, "In smaller Netherworlds, like Toto Bunny, both civilians and Overlords surrendered in exchange of their lives."),
    narrated(9403, 3, "Typically, the Netherworlds that gave in to the tyranny of the Demon Emperor were forced to join the Lost Army and fight the war..."),
    silent(9403, 10, "Episode 3: His Name is Zeroken. End."),

    narrated(9404, 1, "The terrifying news about Roaring Rampant, which was lauded for its great strength, falling under the control of Demon Emperor Void Dark, shook the entire Netherworlds."),
    narrated(9404, 2, "Later historians described their plan of being captured in order to gain entry to the enemy's base as one of the greatest follies in the entire Netherworlds."),
    narrated(9404, 3, "After having seen one of the grander Netherworlds fall, Brutall Beast and Dragon Fang both finally decided to fight back..."),
    silent(9404, 10, "Episode 4: Yellow, Rabbit, and Curry. End."),

    narrated(9405, 1, "Later historians have determined that the strong animosity against Demon Emperor Void Dark was proportional to the amount of territory he had captured."),
    narrated(9405, 2, "But there weren't any big uprisings, because the Demon Generals that worked for the Demon Emperor had everything under control."),
    narrated(9405, 3, "It was said that each Demon General alone were able to take down 2-3,000 Netherworlds apiece..."),
    silent(9405, 10, "Episode 5: The One Who Controls Death. End."),

    narrated(9406, 1, "According to historians, hundreds of brave Overlords stood up to fight the forces of Demon Emperor Void Dark."),
    narrated(9406, 2, "However, the majority of them were not even able to leave a scratch on the Demon Emperor's body, and simply turned into space dust."),
    narrated(9406, 3, "That led to pressure being put on Brutall Beast. Unfortunately, there aren't many records on the rebel army during this time..."),
    silent(9406, 10, "Episode 6: The Sixth Warrior. End."),

    narrated(9407, 1, "At this time, Demon Emperor Void Dark had effective control of over 70% of the entire Netherworlds."),
    narrated(9407, 2, "Even Explocution, after fighting unaided against a Demon General, fell at this time."),
    narrated(9407, 3, "The damage caused in the region of Explocution was never officially counted, but later historians believe over 10 billion Netherworlds fell in its wake."),
    silent(9407, 10, "Episode 7: Past Struggles Part 1. End."),

    silent(9408, 1, "After this, the flames of war spread throughout the entire Netherworlds..."),
    silent(9408, 2, "This was the only time the Demon Emperor left his castle..."),
    silent(9408, 10, "Episode 8: Past Struggles Part 2. End."),

    narrated(9409, 1, "Historians agree that at this point in time, there wasn't a single entity that could stand up to Demon Emperor Void Dark."),
    narrated(9409, 2, "The Overlords of Roaring Rampant and Brutall Beast lost one after another, and their once-lauded grander Netherworlds fell under the control of the Demon Emperor."),
    narrated(9409, 3, "With no one able to stop the Demon Emperor, despair started spreading throughout the entire Netherworlds..."),
    silent(9409, 10, "Episode 9: The New Power. End."),

    narrated(9410, 1, "\"All who disobey Demon Emperor Void Dark shall suffer the pain of death.\""),
    narrated(9410, 2, "It's no exaggeration to say that statement was common knowledge throughout the entire Netherworlds..."),
    silent(9410, 10, "Episode 10: The Memorable Special Sweet Curry. End."),

    narrated(9411, 1, "When the demons found out the truth about how Demon Emperor Void Dark was absorbing energy from random Netherworlds, small rebellions started breaking out in various locations."),
    narrated(9411, 2, "Rumors of how a rebel army was rising up to oppose the Demon Emperor spurred more demons to take action."),
    narrated(9411, 3, "It is said that the demons who lost their ranks and fortunes were pushed into facing off against this great evil by their prides as demons..."),
    silent(9411, 10, "Episode 11: Netherworld Extinction. End."),

    narrated(9412, 1, "According to historians, the fall of Fortress de Gaulle greatly dampened the spirits of the rebellious demons."),
    narrated(9412, 2, "Though they knew about the aggression of the rebel army, they had no plans of taking their fight to Demon Emperor Void Dark directly."),
    narrated(9412, 3, "On the other hand, this faltering on the demons' part was convenient for the rebel army, since these demons wouldn't become further victims of the Demon Emperor..."),
    narrated(9412, 4, "At least, that is how later historians came to view this situation."),
    silent(9412, 10, "Episode 12: Unbridled Killia. End."),

    narrated(9413, 1, "The Demon Emperor's acts of aggression had clearly slowed down."),
    narrated(9413, 2, "Some saw this as a great opportunity to fight back, while others saw it as the calm before the storm and ran away."),
    narrated(9413, 3, "It's no exaggeration to say that every action the Demon Emperor took shaped the future of the entire Netherworlds in some way..."),
    silent(9413, 10, "Episode 13: The Two Killias. End."),

    narrated(9414, 1, "Around this time, the rebel army became a symbol of opposition to the Demon Emperor to the demons who were suffering under his oppression."),
    narrated(9414, 2, "You could credit the rebel army for facing off against the Demon Generals who were working directly under Demon Emperor Void Dark."),
    narrated(9414, 3, "But what no one knew at the time was that the rebel army's true objective was to get revenge..."),
    silent(9414, 10, "Episode 14: Seraphina's Secret. End."),

    narrated(9415, 1, "The curtain is about to fall on the war that was started by Demon Emperor Void Dark, which had brought suffering to so many victims."),
    narrated(9415, 2, "It had lasted for only a blink of an eye, when compared to the long history of the Netherworlds."),
    narrated(9415, 3, "However, it could be said that the drama surrounding the Overlords of this time has fascinated later historians for generations..."),
    silent(9415, 10, "Episode 15: The Ultimate Skill. End."),

    narrated(9416, 1, "The Overlord of Scorching Flame, Red Magnus, united all of the Netherworlds that he rebuilt, and took his position atop Super Scorching Flame."),
    narrated(9416, 2, "The big hearted and hard bodied Red Magnus became a great Overlord, and earned the respect of his underlings. His name has since gone down in history."),
    narrated(9416, 3, "However, the results of his match against Killia were never recorded, which still remain a mystery."),
    narrated(9416, 4, "Temptress Princess Overlord Seraphina resolved the issue of Gorgeous' bankruptcy within a year and regained the prestige of being the richest Netherworld in all the Three Worlds."),
    narrated(9416, 5, "Everyone praised her for her business acumen and beauty, and many gentlemen came from various Netherworlds to propose marriage to her, but she politely refused them all."),
    narrated(9416, 6, "In the official history records, there is no mention of whether the Overlord of Gorgeous, Seraphina, ever married."),
    narrated(9416, 7, "Christo, who spent many years rebuilding various Netherworlds, returned home, where he was awarded the position of Archangel, and was appointed as the Seraph."),
    narrated(9416, 8, "Afterward, his name became best known as one of the key personnel during the incident that shook the Three Worlds, but that is a story for another day."),
    narrated(9416, 9, "The 2nd Overlord of Toto Bunny, Usalia welcomed many demons who preferred peace, and was able to found a utopia for demons."),
    narrated(9416, 10, "Strangely enough, later historians pointed out that the utopia she created might have been what Demon General Majorita sought."),
    narrated(9416, 11, "Soon after the battle ended, Zeroken built a small dojo and devoted his time to spreading the Ultimate Demon Technique."),
    narrated(9416, 12, "The dojo carried the name Goldion's Dojo, in honor of the founder of the Ultimate Demon Technique."),
    narrated(9416, 13, "Zeroken's contribution to Netherworld martial arts, by spreading the Ultimate Demon Technique, which became the basis for many other styles, is immeasurable."),
    narrated(9416, 14, "And... Killia and Liezerota are..."),
    silent(9416, 15, "The End"),

    narrated(9417, 1, "Thanks to the hard work of the rebel army, the Lost Army, who were led by Demon Emperor Void Dark, was annihilated."),
    narrated(9417, 2, "The Overlords of Netherworlds that were freed from oppression began working to rebuild their Netherworlds."),
    narrated(9417, 3, "But even though a great evil had been eliminated, the flames of war hadn't disappeared from the Netherworlds completely."),
    narrated(9417, 4, "In various Netherworlds, conflicts broke out over territory or ideologies."),
    narrated(9417, 5, "In order to suppress these conflicts, the rebel army gathered together once again..."),

    silent(9418, 1, "One night has passed since the fierce battle..."),

    narrated(9420, 1, "No one knows what happened to the Scorching Storm Overlord, Red Magnus, after he challenged Demon Emperor Void Dark..."),

    narrated(9421, 1, "Killia was devastated by how powerless he was in not being able to save the life of the girl, so he left the rebel army."),
    narrated(9421, 2, "The rebel army, after losing its main pillar of strength, stopped functioning as an organization and slowly disbanded..."),
    narrated(9421, 3, "After that, there was no one left to stop the oppression of Demon Emperor Void Dark..."),

    narrated(9422, 1, "The attack from Celestia reduced a great number of Netherworlds to space dust..."),
    narrated(9422, 2, "However, Void Dark was able to evade the attack and quickly retaliated."),
    narrated(9422, 3, "The final war (Armageddon) between the angels and demons is still going on today..."),

    narrated(9423, 1, "Later historians recorded that the traitor, Demon General Bloodis, was executed."),
    narrated(9423, 2, "After that, no one else disobeyed Demon Emperor Void Dark, and even now, his reign of terror continues..."),

    narrated(9424, 1, "The terror of Demon Emperor Void Dark had ended."),
    narrated(9424, 2, "But no one knows anything about the hero who gave up his life for the woman he always loved..."),

    silent(9450, 1, "The Netherworld... A world where the only law that demons live by is survival of the fittest."),
    silent(9450, 2, "In this chaotic world, one man reaches out to those in need of help."),

    silent(9451, 1, "The souls of Humans who have committed crimes go to Hades when they die."),
    silent(9451, 2, "There, they are turned into Prinnies, and then trained to act accordingly."),
    silent(9451, 3, "After Prinnies pass a Prinny Instructor's training regimen, they are shipped off to either one of the Netherworlds or to Celestia. They will face lifetimes of manual labor to pay for their sins."),
    silent(9451, 4, "But, there is one day when Prinnies get to relax and warm their hearts. That day is Sardine Day."),

    silent(9452, 1, "Hades... A blazing pit where sinful Humans are sent after they die."),
    silent(9452, 2, "There, they will be trained so that they can pay for their sins."),
    silent(9452, 3, "Great distress is all that awaits them. And, someone else here is in deep trouble..."),

    silent(9453, 1, "Nether Institute, Evil Academy... The root of evil in this tumultuous Netherworld. It's a Pandora's box of corruption, with the"),
    silent(9453, 2, "Overlord as dean, and greater demons for teachers. Demon students who follow their baser instinct are labeled as honor students at this school of torment."),
    silent(9453, 3, "A blood-spilling, meat-tenderizing event is about to take place...the Evil Academy field trip."),

    silent(9454, 1, "...The atmosphere of the Netherworlds is saturated with evil. Its power is chaotic enough to snuff out a weak angel's life."),
    silent(9454, 2, "Even if one can tolerate this environment, their heart will slowly be poisoned. Be careful when visiting the Netherworlds."),

    silent(9455, 1, "The Netherworlds...a chaotic environment where the strong devour the weak, and evil oppresses righteousness."),
    silent(9455, 2, "But, one legendary Dark Hero shines like a beacon in this chaotic world. His name is..."),

    silent(9456, 1, "Pram the Oracle. Her prophecies have never been wrong."),
    silent(9456, 2, "Her prophecy of the destruction of Zetta's Netherworld proves it..."),
    silent(9456, 3, "Pram has made a new prophecy."),
    silent(9456, 4, "What will be the fate of the Netherworlds...?"),

    silent(9457, 1, "Like birds fly in the sky... Like fish swim in the sea... Demons seek power."),
    silent(9457, 2, "The proof of their existence. The fight never ends for those enticed by power."),
    silent(9457, 3, "Like a ship with its moor cut, they continuously drift, seeking strong opponents in big Netherworlds."),
];

/// A picture page on screen: the object showing it, the picture and the page.
type Shown = (usize, u32, i32);

static SHOWN: Mutex<Vec<Shown>> = Mutex::new(Vec::new());
/// Until this frame the last page is probably still being read out.
static READING_UNTIL: AtomicU64 = AtomicU64::new(0);

fn page_of(picture: u32, page: i32) -> Option<&'static Page> {
    PAGES
        .iter()
        .find(|entry| entry.picture == picture && entry.page == page)
}

/// The story pages that `table`, the game's scene objects, shows.
fn shown_pages(table: &[u8]) -> Vec<Shown> {
    let int = |object: &[u8], offset: usize| {
        i32::from_le_bytes([
            object[offset],
            object[offset + 1],
            object[offset + 2],
            object[offset + 3],
        ])
    };
    table
        .chunks_exact(SCENE_OBJECT_STRIDE)
        .enumerate()
        .filter_map(|(index, object)| {
            let picture = int(object, OBJECT_PICTURE_OFFSET) as u32;
            if !PAGES.iter().any(|entry| entry.picture == picture)
                || object[OBJECT_DRAWN_OFFSET..OBJECT_DRAWN_OFFSET + 8] == [0; 8]
            {
                return None;
            }
            let page = if int(object, OBJECT_LOADING_OFFSET) == -1 {
                i32::from(int(object, OBJECT_PAGE_OFFSET) as i16)
            } else {
                int(object, OBJECT_LOADING_PAGE_OFFSET)
            };
            Some((index, picture, page))
        })
        .collect()
}

/// True once after a page that is probably still being read, so the first line
/// of the conversation that follows can wait for it.
pub(crate) fn take_page_being_read(frame: u64) -> bool {
    frame < READING_UNTIL.swap(0, Ordering::SeqCst)
}

pub(crate) unsafe fn poll_story_pictures(frame: u64) {
    if frame % POLL_FRAMES != 0 {
        return;
    }
    let Ok(base) = module_base() else {
        return;
    };
    let address = base.saturating_add(SCENE_OBJECTS_OFFSET);
    let size = SCENE_OBJECT_COUNT * SCENE_OBJECT_STRIDE;
    if selected_game_language(base) != Some(ENGLISH) || !is_readable_range(address, size) {
        return;
    }
    let shown = shown_pages(std::slice::from_raw_parts(address as *const u8, size));
    let Ok(mut before) = SHOWN.lock() else {
        return;
    };
    let new = shown
        .iter()
        .filter(|entry| !before.contains(entry))
        .copied()
        .collect::<Vec<_>>();
    *before = shown;
    drop(before);
    for (_, picture, page) in new {
        match page_of(picture, page) {
            Some(entry) => read_page(frame, entry),
            None => log_line(&format!(
                "story_picture frame={frame} picture={picture} page={page}"
            )),
        }
    }
}

fn read_page(frame: u64, entry: &Page) {
    let muted = entry.voiced
        && subtitle_speech_state()
            .lock()
            .is_ok_and(|state| !state.enabled);
    // Pages follow each other on their own, so a new one waits its turn.
    let start = frame.max(READING_UNTIL.load(Ordering::SeqCst));
    let spoken = !muted && speak(entry.text, start == frame);
    if spoken {
        LAST_SPEECH_WAS_VOICED_DIALOGUE.store(entry.voiced, Ordering::SeqCst);
        READING_UNTIL.store(
            start + entry.text.len() as u64 * FRAMES_PER_LETTER,
            Ordering::SeqCst,
        );
    }
    log_line(&format!(
        "story_picture frame={frame} picture={} page={} voiced={} muted={muted} spoken={spoken} text={:?}",
        entry.picture, entry.page, entry.voiced, entry.text
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(picture: u32, loading: i32, loading_page: i32, page: i16) -> Vec<u8> {
        let mut bytes = vec![0u8; SCENE_OBJECT_STRIDE];
        let mut put = |offset: usize, value: &[u8]| {
            bytes[offset..offset + value.len()].copy_from_slice(value)
        };
        put(OBJECT_DRAWN_OFFSET, &0x1_0000_u64.to_le_bytes());
        put(OBJECT_LOADING_OFFSET, &loading.to_le_bytes());
        put(OBJECT_LOADING_PAGE_OFFSET, &loading_page.to_le_bytes());
        put(OBJECT_PICTURE_OFFSET, &picture.to_le_bytes());
        put(OBJECT_PAGE_OFFSET, &page.to_le_bytes());
        // The game keeps other data right after the page number.
        put(OBJECT_PAGE_OFFSET + 2, &[0xFF, 0xFF]);
        bytes
    }

    #[test]
    fn pages_are_found_while_loading_and_after() {
        let mut table = object(10, -1, -1, 1);
        table.extend(object(9450, 7, 1, 0));
        table.extend(object(9450, -1, -1, 2));
        assert_eq!(shown_pages(&table), [(1, 9450, 1), (2, 9450, 2)]);
    }

    #[test]
    fn a_removed_object_shows_nothing() {
        let mut table = object(9450, -1, -1, 1);
        table[OBJECT_DRAWN_OFFSET..OBJECT_DRAWN_OFFSET + 8].fill(0);
        assert!(shown_pages(&table).is_empty());
    }

    #[test]
    fn every_page_is_listed_once_and_in_order() {
        for pair in PAGES.windows(2) {
            assert!((pair[0].picture, pair[0].page) < (pair[1].picture, pair[1].page));
        }
        for entry in PAGES {
            assert!(!entry.text.contains("  ") && entry.text.trim() == entry.text);
            assert!(entry.page > 0);
        }
    }

    #[test]
    fn extra_chapters_and_episode_titles_are_always_read() {
        for entry in PAGES {
            if entry.picture >= 9450 || entry.text.starts_with("Episode ") {
                assert!(!entry.voiced, "{}", entry.text);
            }
        }
        assert!(page_of(9401, 1).unwrap().voiced);
        assert_eq!(
            page_of(9450, 2).unwrap().text,
            "In this chaotic world, one man reaches out to those in need of help."
        );
        assert!(page_of(9450, 0).is_none());
    }
}
