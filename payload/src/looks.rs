//! What characters look like, written for this mod. The number is the picture a
//! character uses; the six ranks of a class share one picture in other colours.

use super::*;

const CHARACTER_PICTURE_OFFSET: usize = 0x2E36;
const CLASS_PICTURE_OFFSET: usize = 0xDE;
const CLASS_PLACES: i32 = 806;
const FIRST_CHOICE_COLOR: i16 = 6;

const NAMED: &[(i16, &str)] = &[
    (10, "A lean young man with spiky dark blue hair, pointed ears and sharp orange eyes. He wears a dark blue jacket with a white fur collar, open over his bare chest, dark blue trousers, pink-red gloves and a long scarf that splits into two tattered tails."),
    (20, "Killia with his power released. His hair has turned bright sky blue, pink markings fan out across his forehead, and his eyes glow yellow. The tails of his scarf burn with golden fire."),
    (30, "Killia's face twisted by rage: blood red spiky hair, darker skin, black around glowing eyes and pale blue markings on his forehead. His jacket and fur collar are black, and the tails of his scarf hang like black smoke."),
    (40, "A glamorous young woman with long pink hair in a high ponytail, held by a small golden crown and a black bow, and large violet eyes. She wears a short white and pink dress with black frills, a fluffy dark fur stole and black high heels."),
    (50, "A huge, muscular man with red skin, a single horn on his forehead and a long mane of red hair that burns at the tips. He is bare-chested, with dark metal orbs across his chest, gold bracers and boots, and a ragged fur loincloth over dark trousers."),
    (60, "A slender, elegant man with long sea-green hair that covers one eye, a pair of curved purple horns and glasses. He wears a long black and white coat with gold trim and a short cape over his shoulders."),
    (70, "A small girl with short orange-blonde hair, sleepy red eyes and enormous black and white rabbit ears that she wears on a headband. Dressed in a yellow coat with white fluff, she rides a big, round, droopy-eyed orange rabbit-like beast."),
    (80, "Usalia gone berserk. She crouches on all fours like a wild animal, her face dark red with blank white eyes and a wide open mouth. Her rabbit ears show red and white rings like targets, and she is covered in orange and pink fur with claws."),
    (90, "A small, wild creature on all fours with blank white eyes in a dark red face and a wide open mouth. It has huge rabbit ears with red and white rings like targets, orange and pink fur, and claws."),
    (100, "A cocky young man with tanned skin, golden eyes and wild silver hair standing up above a black headband with a gold zigzag. He wears a black open jacket, baggy dark trousers with a big golden belt buckle, and has a bushy silver tail."),
    (110, "A towering figure completely covered in heavy black armor. The helmet has two horns, a snarling metal mask and small white eyes. A dark sash, gold bracers and gold trim break up the black."),
    (120, "A towering figure completely covered in heavy black armor. The helmet has two horns, a snarling metal mask and small white eyes. A dark sash, gold bracers and gold trim break up the black."),
    (130, "A small girl with pale purple hair in two long ponytails, each held by an animal skull, bright pink eyes and a mean, toothy grin. She wears a short orange fur cape with a purple gem, dark puffy shorts, big orange cuffs and purple boots."),
    (140, "A small girl with pale purple hair in two long ponytails, each held by an animal skull, bright pink eyes and a mean, toothy grin. She wears a short orange fur cape with a purple gem, dark puffy shorts, big orange cuffs and purple boots."),
    (150, "A thin, pale man with swept-back white hair, pointed ears and a cold stare. He wears a long white coat with a high dark red collar and torn edges, over black clothes bound with rings and straps, and black clawed gauntlets."),
    (160, "A thin, pale man with swept-back white hair, pointed ears and a cold stare. He wears a long white coat with a high dark red collar and torn edges, over black clothes bound with rings and straps, and black clawed gauntlets."),
    (170, "A floating woman with dark skin, glowing pink-red horns shaped like flames and a mass of long white hair. Her eyes are pink and empty. Black armor covers her arms and legs, and she has a long white tail with a dark tuft."),
    (180, "A gentle-looking young woman with very long wavy golden hair, a big blue ribbon on her head, golden eyes and pointed ears. She wears a white blouse, a blue bodice and a long brown skirt, and has a thin tail with a brown tuft."),
    (190, "A small penguin-like creature in orange instead of the usual blue, with round staring eyes and light blue peg legs. It has tiny blue bat wings and carries a light blue pouch with a skull on it."),
    (200, "A gaunt zombie with brown skin, a long pointed nose, bulging eyes, a tuft of black hair and a tongue hanging out. It holds its arms stretched forward. It wears bandages, a red belt and one red boot."),
    (210, "A gaunt zombie with yellowish skin, a long pointed nose, bulging eyes, a tuft of black hair and a tongue hanging out. It holds its arms stretched forward. It wears bandages and one black boot."),
    (220, "A furious young man with red skin, blank white eyes and shaggy dark gray hair. He wears a short black jacket with a white pattern on the sleeves, open over his bare chest, and very wide black trousers."),
    (230, "A hulking beast man with dark gray skin, a pig's pink snout, tusks and red horns. A tiny pink and gold crown sits on his head, and he wears red bracers and a golden fur-trimmed royal cape."),
    (240, "A young woman with short black hair held by crossed hairpins and dark gray eyes. She wears a white and dark blue coat with thick black fur trim over a dark top, a belt, shorts and long black stockings."),
    (250, "A massive wrestler in an orange and dark pink mask with a wide toothy grin and a bushy orange tail of hair at the back. He is bare-chested with a dark star on his chest, and wears a champion's belt, boxing gloves and orange boots."),
    (260, "A floating jackal-headed beast with dark gray skin, no legs but a long curling tail, and feathered dark wings. It wears an Egyptian style headdress in black and gold stripes, and its clawed arms are wrapped in bandages."),
    (270, "A giant moth-like creature that floats in the air, with round purple eyes in a green head, a fluffy collar, dark leaf-shaped antennae and big purple wings with green spots."),
    (280, "A large walking mushroom with a blue, wart-covered cap, a gray stem with a small grumpy face and yellow eyes, sitting on a mound of gray earth."),
    (290, "A fox woman with purple hair, white-tipped fox ears, pale skin and a confident smile. She sits surrounded by nine huge purple tails, holds a long thin pipe and wears a loosely draped dark red robe with a gold pattern."),
    (300, "A black dragon with two heads, bat-like wings and a tail with a claw at the end. Fire burns in its throats. It has white claws and wears a padlock on a collar."),
    (310, "An enormous, round-backed bear with dark red and bright red fur, arms longer than its legs and yellow claws. It has a jagged yellow mark on its back and a glowing yellow belly with teeth like a second mouth."),
    (320, "A tall, grinning pirate with long wavy pale pink hair under a purple bandana. He wears a long purple coat with a white flame pattern, a white ruffled shirt, wide black trousers and red boots."),
    (330, "An enormous, round-backed bear with black and dark blue fur, arms longer than its legs and pink claws. It has a jagged pink mark on its back and a glowing pink belly with teeth like a second mouth."),
    (340, "A fox woman with black hair, white-tipped fox ears, blue-gray skin and a sly smile. She sits surrounded by nine huge dark gray tails, holds a long thin pipe and wears a loosely draped beige and black robe."),
    (350, "A black dragon with two heads, bat-like wings and a tail with a claw at the end. Fire burns in its throats. It has dark pink claws and wears a padlock on a collar."),
    (360, "A headless knight in dark steel armor. Where the head should be, a pale pink flame burns. The knight sits on a red skeletal dragon steed with a bony tail, and carries a red lance and a dark shield."),
    (370, "A floating jackal-headed beast with dark red skin, no legs but a long curling tail, and feathered red wings. It wears an Egyptian style headdress, and its clawed arms are wrapped in bandages."),
    (380, "A shadowy double of a thin man with swept-back dark hair, gray skin and glowing red eyes. He wears a long dark gray coat with a high red collar and torn edges, over black clothes bound with rings, and black clawed gauntlets."),
    (390, "A quiet girl with chin-length light blue hair that covers one eye, a red eye and a big red ribbon like rabbit ears. She wears a white and red dress, long white stockings and red shoes, and hugs a white stuffed rabbit."),
    (400, "A girl in a big red pirate hat with a white skull, with blonde hair in thick drill-shaped curls. She wears a blue skirt with white frills, a red sash and red boots, and holds a ship's wheel."),
    (410, "A tall floating metal pyramid with a needle-sharp spire. Bright pink glass shines through its dark frame."),
    (420, "A stern young man with messy red hair, gray skin and purple eyes. He wears purple-pink plate armor with a glowing orange core in the chest, and a lavender cape with a white lining."),
    (430, "A small penguin-like creature in black, with red-ringed eyes, a red belly, tiny red bat wings and gray peg legs. It carries a black pouch with a red skull."),
    (440, "Killia's dark double. He has the same spiky dark blue hair, orange eyes, white fur collar and two-tailed scarf, but his jacket and trousers are nearly black."),
    (500, "Seraphina dressed as a bunny girl. Her long pink hair is in a high ponytail with black rabbit ears on top. She wears a red one-piece suit with a bow tie, dark tights, white cuffs and heels, and her fluffy dark stole."),
    (510, "A small, smirking boy with red eyes and bright blue hair, from which two long strands stick up like antennae. He is bare-chested, with a long tattered red scarf, red shorts, dark gloves with gold bands and big red shoes."),
    (520, "A small demon girl with red eyes and dark red hair in two spiky pigtails. She wears a black leather outfit with a short top, a mini skirt, long gloves and thigh-high boots, a skull earring, and has little bat wings and a pointed tail."),
    (530, "A sweet-faced girl with very long blonde hair, red eyes and a big red ribbon on her head. She wears a short white dress with red bows, and has small red bat wings and a pointed tail with a white bow."),
    (540, "A cheerful little girl with brown hair tied up in two big loops like rabbit ears, and bright pink eyes. She wears a frilly white and light blue dress with ribbons, wooden sandals, and has small white wings."),
    (550, "A girl with long bright blue hair, two long strands sticking up like antennae, and fierce red eyes. She wears a red bikini-style top, torn red trousers, a long tattered red scarf and dark gloves with gold bands."),
    (560, "A quiet girl with chin-length light blue hair that covers one eye, a red eye and a big red ribbon like rabbit ears. She wears a short white dress with a red tie, separate white sleeves and white stockings, and carries a stuffed white rabbit."),
    (570, "A thin young man with messy black hair, red eyes and pale skin. He wears a dark suit with white gloves and a red brooch at the neck, and a long black cape with a red lining that ends in tatters."),
    (580, "A tall man with long, wild silver hair, golden eyes, tanned skin and a wolf's silver tail. He wears a red and black jacket open over his bare chest, tight black trousers and fingerless gloves."),
    (590, "A young woman with pink hair in two long tied strands and cool blue eyes. She wears a short pink and black ruffled dress with white cuffs and pink heeled shoes, and has one pair of small white angel wings."),
    (600, "A girl with very long brown hair and brown eyes. She wears a blue cap that looks like the head of a penguin with a yellow beak, a blue school jacket with a white blouse, dark shorts, black stockings and loafers."),
    (610, "A small girl with purple hair, red eyes and little red horns, with a big yellow monster eye on her forehead. Her tight dark purple suit is covered with more yellow eyes, and two monstrous tentacle creatures grow out of her back."),
    (620, "A blond boy with bright pink-red eyes and a grumpy face, in an oversized green hooded coat. The hood looks like a skull with headphones, and his shoes have skulls too. He carries a small blue flame."),
    (630, "A lively girl with blue hair and blue eyes, with yellow goggles pushed up on her head. She wears a tight black sports suit, a red scarf that trails behind her like a cape, white gloves and gray boots."),
    (640, "A boy with wild white hair, small glasses, red eyes and a manic grin. He wears black clothes with white shorts, a dark red cape over his shoulders and one big glove covered with switches."),
    (650, "A small girl with chin-length bright pink hair, big ridged black horns and pink eyes. She wears a black and white school uniform with pink ribbons, black tights and pink-laced boots, has little bat wings and a tail, and carries a giant skull-covered book."),
    (660, "A stern young woman with blonde hair, red eyes and a tail, in a black military uniform with red and gold trim, a big officer's cap with a winged badge, white gloves, and high boots with gold buckles."),
    (670, "An eager young man with messy dark gray hair and one strand sticking up. He wears a white coat, a long red scarf, gray trousers and boots, and gray gauntlets."),
    (680, "A princess with green eyes and pale blonde hair so long and thick that it covers her whole back like a cloak. She wears a silver tiara with a blue stone, a short pale blue and navy dress with fur at the neck, and navy boots."),
    (690, "A swamp witch with extremely long golden hair that has pointed tufts like animal ears and braided ends, green eyes and a wicked grin. She wears a dark ruffled two-piece outfit with gold trim, and in her portrait a tattered black witch's hat."),
    (700, "A young man with spiky dark red hair and one strand sticking up, and a determined look. He wears a white sleeveless shirt with a red tie, wide dark gray trousers, a red sash and black arm guards."),
    (710, "An elegant young woman with golden hair pinned up in a ponytail with roses, and red eyes. She wears a black ball gown with red frills, a big golden bow at the waist, long dark sleeves and blue jewels."),
    (720, "A flashy man with blond hair and one long purple strand hanging over his face. He wears a long white coat with a high pointed collar, open over his bare chest, a gold chain and tight purple trousers."),
    (730, "A fierce man with a wild mane of red hair full of curved points, pale skin and pointed ears. He wears a long dark coat with a red lining, red and black striped sleeves, crossed red straps over his chest and black boots."),
    (740, "A pale girl with very long white hair, piercing red eyes, black cat-like horns and small gray wings. She wears a white dress with red trim, chunky gray bracelets and white shoes."),
    (750, "A small girl with dark red hair in two big pigtails, a tiny golden crown and pale gray eyes. She wears a red and gold dress with a white frilled skirt, red stockings and purple and gold boots."),
    (760, "A confident woman with chin-length bright red hair, big curved silver horns and red eyes. She wears a tight dark red and black outfit with white flared edges, wide gold-patterned cuffs and black high-heeled boots."),
    (770, "A gigantic armored demon with dark blue skin, small glowing red eyes and huge curved horns. More horns rise from its shoulders. It wears a gold belt and a black cape with a red lining, and stands far taller than anyone else."),
    (780, "Flonne as an angel idol. Her golden hair is in one big side ponytail with pink heart-shaped ornaments, and her eyes are blue. She wears a short pink and white outfit with ribbons, long gloves, thigh-high pink boots and small white wings."),
    (790, "Valvatorez at full power. His messy black hair covers one eye, and his face is pale and stern. He wears a dark suit with gold panels, a white collar with a red brooch, white gloves and a tattered black cape with a red lining."),
    (800, "Artina as a nun. She has very long pink hair, blue eyes and a kind smile, and wears a dark blue dress with a white collar and a white bow at the waist, and brown laced boots."),
    (810, "Rozalin in darker colors. Her pinned-up hair is pale white-blonde, and her red eyes are ringed with black. She wears a black ball gown with purple frills and a big cream-colored bow."),
    (820, "A tall floating metal pyramid with a needle-sharp spire. Red glass shines through its dark frame."),
    (830, "A tall floating metal pyramid with a needle-sharp spire. Blue glass shines through its dark frame."),
    (840, "A tall floating metal pyramid with a needle-sharp spire. Green glass shines through its dark frame."),
    (850, "A tall floating metal pyramid with a needle-sharp spire. Yellow glass shines through its dark frame."),
    (2400, "A dead pirate with long wavy purple hair under a bandana, in a long light purple coat with a white pattern, a ruffled shirt and blue trousers."),
    (2430, "A dead soldier rabbit with purple fur, long feathery ears, a white fur cap, sunglasses and a big sword on its back."),
];

/// First picture number, what the class looks like, and its colours:
/// the six ranks, then the four a recruited unit can have.
const CLASSES: &[(i16, &str, &[&str])] = &[
    (1010, "A tough, bare-chested young man with messy hair, a wide headband and a confident grin. He wears baggy trousers with a sash, heavy gauntlets, boots and a long scarf.",
        &["Brown hair, dark red headband and scarf.", "Bright red hair, black headband and scarf.", "Green hair, reddish brown headband and scarf.", "Golden hair, dark green headband and scarf.", "Blue hair, olive green headband and scarf.", "Black hair, dark pink headband and scarf.", "Purple hair, purple scarf.", "Dark blue hair, green scarf.", "Silver hair, blue scarf.", "Dark gray hair, gray skin, dark red scarf."]),
    (1020, "An energetic young woman with short hair, a strand sticking up on top and a headband. She wears a strapless leather top, a belt with pouches, shorts, and heavy metal boots up to the knee.",
        &["Green hair.", "Purple hair.", "Brown hair.", "Teal hair.", "Pale blonde hair.", "Dark red hair.", "Blue hair, golden top.", "Silver hair, red top.", "Dark violet hair, teal top.", "Dark green hair, gray skin, gray top."]),
    (1030, "A small, smiling boy with big round eyes and tiny glasses. He is wrapped in an oversized hooded cloak whose hood looks like an animal with floppy ears, with shorts and floppy boots.",
        &["Pale hair, brown cloak.", "Blue hair, dark red cloak.", "Brown hair, green cloak.", "Green hair, blue cloak.", "Golden brown hair, purple cloak.", "Silver hair, black cloak.", "Pale lilac hair, golden brown cloak.", "Pale gray hair, gray-brown cloak.", "Blonde hair, pink cloak.", "Gray hair, gray skin, black cloak."]),
    (1040, "A little girl with very long straight hair, big eyes and her tongue sticking out. She wears a dark old-fashioned dress with frills and an oversized bow both on her head and at her neck.",
        &["Pink-red hair, white bows.", "Light green hair, pale blue bows.", "Bright blue hair, white bows.", "Orange hair, white bows.", "Purple hair, yellow bows.", "White hair, dark red bows.", "Blonde hair, lilac bows.", "Black hair, violet bows.", "Pink-purple hair, lilac bows.", "Black hair, gray skin, dusty red bows."]),
    (1050, "A fierce martial artist with tanned skin, long pale hair and an angry shout on his face. He wears an open jacket with a flame pattern on the sleeves and very wide dark trousers.",
        &["Silver hair, red jacket.", "Pale blue hair, green jacket.", "Cream-colored hair, golden jacket.", "Blue-gray hair, purple jacket.", "Pink hair, purple-gray jacket with dark red.", "Gray hair, reddish skin, dark blue jacket.", "Bright red hair, dark jacket.", "Yellow hair, orange jacket.", "White hair, light blue jacket.", "Dark blue-gray hair, gray skin, dark red jacket."]),
    (1060, "A spirited young woman with her hair in two tufts high on her head. She wears a Chinese style top with very wide sleeves, a white apron cloth, baggy blue trousers and cloth shoes.",
        &["Pink-red hair, orange top.", "Black hair, green top.", "Green hair, orange-red top.", "Blonde hair, turquoise top.", "Dark purple hair, red top.", "Dark red hair, dark gray top.", "Dark blue hair, blue top.", "Light brown hair, blue top.", "Orange hair, white and red top.", "Dark blue hair, pale blue skin, dark top."]),
    (1070, "A pale girl whose straight fringe hides her eyes completely, with two short tied-up tails of hair and a wide, fanged smile. She wears a long white strapless gown that spreads at the bottom like the petals of a dark red flower, and shackles on her wrists.",
        &["Sand-colored hair, dark red trim.", "Blue-gray hair, green trim.", "Light green hair, purple trim.", "Dusty pink hair, blue trim.", "Golden brown hair, brown trim.", "Pale blonde hair, silver trim.", "Sand-colored hair, blue trim.", "Lilac hair, dark red trim.", "Red hair, dark trim.", "Gray hair, gray skin."]),
    (1080, "A calm woman who keeps her eyes closed as if in prayer, with a high forehead and very long straight hair. She wears a long, tight dark gown that flares at the hem, with feathers around the shoulders.",
        &["Golden orange hair, light blue feathers.", "Lavender-gray hair, cream feathers.", "Olive green hair, golden feathers.", "Blue hair, white feathers.", "Copper hair, brown feathers.", "Silver-white hair, purple feathers.", "Olive gray hair.", "Pink-red hair.", "Dark gray hair, blue skin.", "Cream-colored hair, gray skin."]),
    (1090, "A nimble cat-like child with a pointed cap, big goggles on top and slit pupils. The outfit is a short open jacket, a wide spiked collar, shorts, striped stockings, big paw-like boots and a fluffy tail.",
        &["Brown cap and jacket, orange goggles.", "Red cap and jacket, purple goggles.", "Purple cap and jacket, green goggles.", "Green cap and jacket, yellow goggles.", "Blue cap and jacket, turquoise goggles.", "Black cap and jacket, pink goggles.", "White cap, purple goggles.", "Olive green cap, blue goggles.", "Red cap, red goggles.", "Dark brown cap, gray skin, orange goggles."]),
    (1100, "A zombie maid with unnaturally colored skin, stitches and one wide staring eye, the other hidden behind her hair. Her hair hangs in two long wavy tails. She wears a frilly maid's uniform with a white apron and headdress.",
        &["Blue skin, ash blonde hair, black uniform.", "Pale pink skin, gray-blue hair, blue uniform.", "Pale blue-white skin, orange-brown hair, golden uniform.", "Pale skin, green hair, light green uniform.", "Yellowish skin, pink hair, red uniform.", "Purple skin, khaki hair, black uniform.", "Blue skin, dark green hair.", "Pink skin, dark red hair.", "White skin, teal hair.", "Gray skin, blue-gray hair."]),
    (1110, "A neat young girl with big eyes and hair in two thick, drill-shaped curls. She wears a scarf, a strapless bodice, separate sleeves and a knee-length skirt with a white frilled hem.",
        &["Golden blonde hair, brown scarf, dark blue and purple dress.", "Green hair, green scarf.", "Pale blue hair, light blue scarf, pink dress.", "Dark gray hair, gray scarf, brown dress.", "Orange-red hair, rust-red scarf, red dress.", "Bright blue hair, blue scarf, purple dress.", "Pink-red hair, dark red scarf.", "Turquoise hair, teal scarf.", "Golden brown hair, olive scarf.", "Ash brown hair, gray skin, brown scarf."]),
    (1120, "A shady gunslinger with a grin full of teeth and a face hidden in shadow. A giant floppy hat with two holes like a skull's eye sockets, a ragged fringed poncho, a short top, a gun belt and black fringed trousers complete the look.",
        &["Blue hat, sand-colored poncho.", "Golden yellow hat, red poncho.", "Purple hat, gray poncho, red hair.", "Green hat, golden poncho.", "Red hat, reddish brown poncho.", "Black hat, dark red poncho, orange hair.", "Dark red hat, blue poncho.", "Brown hat, gray poncho.", "Gray-brown hat, dark brown poncho.", "Black hat, pale yellow poncho."]),
    (1130, "A silent ninja with a dark mask over nose and mouth and long swept hair that hides one eye. He wears dark close-fitting clothes, arm guards, baggy trousers tied at the knee and a scarf that flutters behind him.",
        &["Silver hair, reddish brown scarf.", "Pale blonde hair, dark green clothes with blue.", "Light brown hair, brown clothes with orange.", "Pale blue hair, dark blue-gray clothes.", "Black hair, dark gray clothes.", "Purple hair, dark red clothes.", "Orange hair, blue clothes.", "Red hair, dark brown clothes.", "Dark blue-gray hair, black clothes.", "Dark red hair, dark gray clothes."]),
    (1140, "A young swordswoman with a straight fringe and a very long ponytail tied with a white ribbon. She wears a cropped shrine maiden's top with wide sleeves, a wide pleated skirt-like pair of trousers tied with a big white bow, and straw sandals.",
        &["Black hair, red clothes.", "Dark blue hair, blue-gray clothes.", "Dark purple hair, olive green clothes.", "Dark teal hair, blue clothes.", "Red hair, dark red clothes.", "Dark brown hair, gray clothes.", "Purple-brown hair, pink trim.", "Dark violet hair, purple and gold trim.", "Black hair, very pale skin, white trim.", "Violet-gray hair, gray skin, red trim."]),
    (1150, "A serious lady knight with long wavy hair and a hairband. Heavy plate armor covers her chest, arms and legs, with a cloth panel hanging from the waist.",
        &["Purple hair, silver armor.", "Black hair, dark purple armor.", "Brown hair, green armor.", "Blue hair, blue armor.", "Navy hair, red armor.", "Pale blonde hair, white armor.", "Red hair, purple armor.", "Dark teal hair, dark gray armor.", "Blonde hair, golden armor.", "Pale gray hair, gray skin, gray armor."]),
    (1160, "A composed woman with short, neat hair and big blue eyes. She wears a fitted uniform with a short shoulder cape held by a jewelled brooch, a long white cloth panel in front, one wide sleeve and white boots.",
        &["Orange-brown hair, white uniform, blue jewel.", "Blue hair, light blue uniform, green jewel.", "Dark brown hair, white uniform, dark blue jewel.", "Light green hair, white uniform, purple jewel.", "Red hair, cream uniform with a brown cape.", "Purple hair, blue uniform with a purple cape.", "Dark brown hair, cream uniform with a dark blue cape.", "Silver hair, red uniform with a black cape.", "Blonde hair, white uniform with a dark red cape.", "Gray-green hair, gray skin, pale blue uniform."]),
    (1170, "A handsome, softly smiling young angel with chin-length hair falling over his eyes and a thick fur collar. He wears a long white and light blue striped tunic, metal shin guards and has a tail.",
        &["Pale blonde hair.", "Dusty pink hair.", "Light green hair.", "Light blue hair.", "Purple hair.", "Silver hair.", "Dark blue-gray hair, light blue fur.", "Reddish brown hair, white fur.", "Golden orange hair, beige fur.", "Silver hair, gray skin, gray fur."]),
    (1180, "A sly young woman in small glasses, with chin-length hair. She wears a tight ribbed knit dress, a long flowing coat with a high collar slipping off one shoulder, and flat shoes.",
        &["Blonde hair, pink dress.", "Green hair, orange-brown dress.", "Red hair, bright red dress.", "Light blue hair, green dress.", "Dusty pink hair, gray dress.", "Silver hair, golden brown dress.", "Dark gray hair, green dress.", "Dark red hair, olive green dress.", "Pink hair, blue dress.", "Violet-gray hair, gray skin, gray dress."]),
    (1190, "A massive wrestler in a full face mask with a huge toothy grin and a bushy mane at the back of his neck. He is bare-chested with a star on his chest, and wears a champion's belt, boxing gloves, knee pads and laced boots.",
        &["Dark red and white mask, golden mane.", "Green and white mask, orange mane.", "Blue and white mask, silver mane.", "Yellow and black mask, pale mane.", "Purple and pink mask, pink mane.", "Dark blue and yellow mask, golden gloves.", "Black and red mask.", "Blue and red mask.", "White and yellow mask.", "Gray and pink mask."]),
    (1200, "A dashing, grinning pirate with long wavy hair under a bandana. He wears a long coat with gold trim and big cuffs, a white ruffled shirt, wide trousers and boots.",
        &["Teal hair, dark red bandana and coat.", "Dark brown hair, yellow bandana, red shirt.", "Green hair, dark green bandana.", "Blue hair, light gray bandana.", "Red hair, purple bandana.", "Black hair, black bandana, white shirt.", "Dark gray hair, dark red bandana.", "Light blue hair, black bandana.", "Green hair, golden bandana.", "Dark blue hair, navy bandana."]),
    (1210, "A dreamy woman with long flowing hair in a low ponytail and huge leaves on her head like rabbit ears. Her gown looks like an open flower, with leaf-shaped edges, leafy cuffs and a long split skirt.",
        &["Blue hair, bright green leaves.", "Lavender hair, pink leaves.", "Light brown hair, pale gray leaves.", "Light blue hair, blue and pink leaves.", "Red hair, teal leaves.", "Violet hair, pink leaves, dark gown.", "Brown hair, orange leaves.", "Light blue hair, blue leaves.", "Dark green hair, turquoise leaves.", "Silver hair, gray skin, lilac leaves."]),
    (1220, "A grim young knight with messy hair, gray skin and glowing eyes. He wears spiky plate armor with a high collar and a glowing orb set in the chest, and a long cape with a white lining.",
        &["Black hair, purple armor, pink orb, red cape.", "Dark teal hair, blue armor, light blue orb.", "Red hair, olive armor, green orb, yellow cape.", "Navy hair, dark green armor, blue orb, brown cape.", "Black hair, red armor, orange orb, black cape.", "Purple hair, black armor, pink orb, purple cape.", "Black hair, black armor, pink orb.", "Blond hair, blue armor, pink orb.", "Red hair, orange armor, white orb.", "Silver hair, black armor, purple orb."]),
    (1230, "A young woman with short hair held by crossed hairpins. She wears a coat with thick fur trim over a dark top, a belt, shorts and long stockings.",
        &["Black hair, white coat.", "Black hair, blue coat.", "Black hair, yellow fur.", "Black hair, green eyes.", "Gray hair, red trim.", "Dark blue hair.", "Dark pink hair, pink top.", "Dark blue hair, gray top.", "Reddish brown hair, dark red top.", "Black hair, gray skin, black top."]),
    (1240, "A calm young angel woman with short, neat hair and lowered eyes. Fluffy feathers cover her shoulders. She wears a white uniform with a long colored cloth panel in front, a bow at the waist, long gloves and metal boots.",
        &["Orange hair, orange cloth.", "Blue hair, light blue cloth.", "Light green hair, green cloth.", "Pink-red hair, pink cloth.", "Lilac hair, purple cloth.", "Light brown hair, brown cloth.", "Mint green hair, lilac feathers.", "Dusty pink hair, beige feathers.", "White hair, pale gray feathers.", "Silver hair, gray skin, dark gray feathers."]),
    (1250, "A female ninja with her hair tied up in a wild ponytail, sharp eyes and a cloth mask over nose and mouth that trails off like a scarf. She wears a short dark top, a rope belt, baggy trousers and metal shin guards.",
        &["Dark blue hair, gray mask.", "Golden hair, blue mask.", "Dark red hair, green mask.", "Purple hair, light blue mask.", "Brown hair, pink mask.", "White hair, red mask.", "Pink hair, gray mask.", "Dark purple hair, orange mask.", "Khaki hair, white mask.", "Dark blue hair, gray skin, dark gray mask."]),
    (1260, "A shaman who wears an animal skull with horns like a helmet, with dark hair and glowing eyes showing underneath. The outfit is a short leather top, a laced skirt, bandages, and thick fur around the neck, wrists and ankles.",
        &["White skull, dark brown hair, red eyes.", "White skull, black hair, yellow eyes.", "Yellowish skull, black hair, red eyes.", "White skull, purple hair, white eyes.", "White skull, dark blue hair, light blue eyes.", "Bright red skull and fur, black hair.", "Gray skull, teal hair, light blue eyes.", "White skull, dark green hair, red eyes.", "Blue-gray skull, dark blue hair, purple eyes.", "Dark gray skull, black hair, green eyes."]),
    (2010, "A small penguin-like creature with round staring eyes, a yellow beak and two peg legs instead of feet. Stitches cross its chest, tiny bat wings sit on its back, and it carries a pouch with a skull on it.",
        &["Blue.", "Pink-purple.", "Green.", "Red.", "Black.", "Golden brown.", "Orange-brown.", "Dark blue.", "Dark green.", "Dark gray, with a blue beak."]),
    (2020, "A small, skinny demon with a long chin, long pointed ears, black horns and big bat wings. It sticks its tongue out, and wears only a white loincloth and heavy wristbands.",
        &["Red skin, blond hair.", "Blue skin, brown hair.", "Yellow skin, white hair.", "Green skin, white hair.", "Pink skin, gray hair.", "Black skin, red hair.", "Dark blue skin, pale blue hair.", "Purple skin, golden hair.", "White skin, pink hair.", "Dark gray skin and hair."]),
    (2030, "A short, stocky orc with a pig's snout, small tusks and glowing eyes. A spiked iron helmet nearly as big as its body is pulled down over its head. It carries a huge spiked iron club and has a tail.",
        &["Reddish brown skin.", "Blue-gray skin.", "Dark red skin, red helmet.", "Green skin.", "Yellow skin, blue eyes and nose.", "Dark gray skin.", "Golden brown helmet, red eyes.", "Dark red helmet, gray eyes.", "Gray helmet, orange eyes.", "Dark brown helmet, bright red eyes."]),
    (2040, "A cool rabbit soldier in dark sunglasses and a fur cap with a rabbit badge. It has long ears that end in feathery tufts, a white chest and tail, and a broad sword slung across its back.",
        &["Brown fur, red badge.", "Pink fur, red badge.", "Light blue fur, green badge.", "Yellow fur, gray badge.", "Dark purple fur, purple badge.", "Pale gray fur, purple badge.", "Red fur, golden badge.", "Teal fur, gray badge.", "Dark blue fur, yellow badge.", "Dark brown fur, brown cap, red badge."]),
    (2050, "A tiny fairy with a leaf-shaped cap of hair that curls up at the tip, fin-like ears and big eyes. She has leafy green legs and arms, and sits on an old metal lantern.",
        &["Green hair.", "Orange-brown hair.", "Yellow-green hair.", "Violet hair.", "Blue hair.", "Pale pink hair.", "Golden hair.", "Dark blue hair.", "Dark red hair.", "Silver hair."]),
    (2060, "A puddle of thick, dripping slime that wears a horned animal skull on top. The slime oozes out through the skull's open mouth.",
        &["Bright green slime.", "Red slime.", "Blue slime.", "Orange slime.", "Pink slime.", "Dark gray slime.", "Light blue slime.", "Golden slime.", "Dark red slime.", "Gray-green slime."]),
    (2070, "A chubby, sleepy little creature in what looks like a cat costume: a round face with closed eyes peeks out under a cat-head hood. It has a fluffy collar with a big bell, a pale belly and a striped tail.",
        &["Brown.", "Blue.", "Light orange-brown.", "Dark green.", "Red.", "Pink.", "Reddish brown.", "White.", "Violet.", "Dark grayish brown."]),
    (2080, "A giant moth-like warrior that floats in the air, with big round eyes that glow, leaf-shaped antennae, a fluffy collar, clawed arms and large wings with round spots.",
        &["Purple wings, red eyes.", "Dark blue wings, green eyes.", "Dark brown wings, dark green eyes.", "Dark red wings, orange eyes.", "Dark green wings, light blue eyes.", "Dark violet wings, orange-red eyes.", "Dark purple body, blue eyes.", "Dark blue and gray body, red eyes.", "Brown body, blue eyes.", "Black body, red eyes."]),
    (2090, "A gaunt zombie with a long pointed nose, bulging eyes, a tuft of hair standing up and a long tongue hanging out. It holds its arms stretched forward, and wears bandages, a loincloth and a single boot.",
        &["Green skin.", "Pink skin.", "Blue skin.", "Purple skin.", "Yellowish skin.", "Dark gray skin.", "Dark red skin.", "Gray skin.", "Dark blue skin.", "Dark gray-green skin."]),
    (2100, "A large walking mushroom with a tall, wart-covered cap and a small grumpy face on its stem, sitting on a mound of earth.",
        &["Red cap, light brown stem.", "Green cap, pale stem.", "Orange cap, brown stem.", "White cap, gray stem.", "Black cap, brown stem.", "Purple cap, pale pink stem.", "Reddish brown stem.", "Yellow cap, yellow stem.", "Green cap, green stem.", "Purple cap, gray-brown stem."]),
    (2110, "A plant woman growing out of a giant open flower. Her hair falls over one eye and is decorated with roses, and golden berries hang around her waist. A coiled green vine serves as her lower body.",
        &["Green skin, orange hair, red flower.", "Gray skin, red hair.", "Yellow-green skin, green hair.", "Blue skin, pale blonde hair.", "Golden skin, dark gray hair.", "Blue skin, purple hair.", "Brown skin, sand-colored hair.", "Light skin, pale blonde hair.", "Green skin and hair.", "Gray skin and hair."]),
    (2120, "A wild cat-like fighter with animal ears, a big bow in her hair and a thick bushy tail. Fur covers her forearms and legs, ending in oversized white paws with claws.",
        &["Pink-red hair, orange-brown fur.", "Dark blue hair, blue fur.", "Dark brown hair, green ears.", "Light brown hair, brown fur.", "Bright pink hair, gray fur.", "Dark gray hair, golden paws.", "Silver hair, gray fur.", "Dark red hair, blue-gray fur.", "Dark green hair, pale violet fur.", "Dark brown hair, sand-colored fur."]),
    (2130, "A small floating sea spirit with short hair, two long horns that stand up like rabbit ears and a surprised round mouth. She wears a little cape with a heart-shaped gem, and her body ends in a smooth tail instead of legs.",
        &["Pink, with a red heart.", "Light blue, with a purple heart.", "Yellow, with a green heart.", "Mint green, with a pink heart.", "Purple, with a red heart.", "Pale gray, with a blue heart.", "Gray, with a dark red heart.", "Orange, with a blue heart.", "Lilac, with a dark red heart.", "Dark red, with a red heart."]),
    (2140, "A demon woman with curved silver horns, wide pointed bat wings and a long tail with a heart-shaped tip. She hovers in a short, tight outfit with long gloves and thigh-high boots.",
        &["Pink-red hair.", "Olive blonde hair.", "Blue hair.", "Brown hair.", "Lilac hair.", "Silver hair.", "Dark gray hair.", "Turquoise hair.", "Pink-purple hair.", "Dusty purple hair, gray skin."]),
    (2150, "A floating jackal-headed beast with feathered wings, no legs but a long curling tail, and clawed arms wrapped in bandages. It wears a striped Egyptian style headdress.",
        &["Gray skin, blue and gold headdress.", "Brown skin, red and white headdress.", "Sand-colored skin and headdress.", "Dark red skin, black and orange headdress.", "Blue skin, turquoise headdress.", "Dark blue-gray skin, purple headdress.", "Blue skin, red and white headdress.", "Yellow skin and headdress.", "Gray-green skin, brown headdress.", "Dark brown skin, dark red headdress."]),
    (2160, "A hulking beast man with a pig's snout, big crooked teeth, tusks and horns. A tiny royal crown sits on his head, and he wears heavy bracers and a long cape with a thick fur collar.",
        &["Brown skin, red crown.", "Pink skin, orange crown.", "Green skin, turquoise crown.", "Red skin, purple crown.", "Blue skin, golden crown.", "Black skin, red crown, golden fur.", "Pinkish gray skin, blue crown.", "Dark purple-gray skin, purple crown.", "White skin, pink crown.", "Dark brown skin, gray crown."]),
    (2170, "An enormous, round-backed bear whose clawed arms are longer than its legs. It has a jagged mark on its back and a glowing belly lined with teeth, like a second mouth.",
        &["Brown fur, red belly.", "Dark gray fur, bright blue belly.", "Dark green fur, yellow belly.", "Dark purple fur, orange belly.", "Dark blue fur, silver belly.", "Dark brown fur, violet belly.", "Gray fur, red belly.", "Black fur, gray belly.", "Brown fur, yellow belly.", "Black fur, red belly."]),
    (2180, "A muscular horned demon that stands upright like a man, with a beast's head, long curved horns, a spiked back and a thick tail. Flames burn around it.",
        &["Red, with orange flames.", "Green, with green flames.", "Blue, with orange flames.", "Pink, with blue flames.", "Pale gray and red, with yellow-green flames.", "Black, with gray flames.", "Dark red, with yellow flames.", "Gray-green, with turquoise flames.", "Dark gray, with pink flames.", "Dark red and black, with white flames."]),
    (2190, "A fox woman with fox ears, pale skin, painted marks on her face and a sly smile. She sits surrounded by nine huge bushy tails, holds a long thin pipe and wears a loosely draped patterned robe.",
        &["Pale golden hair and tails.", "Light brown hair and tails.", "Light blue hair and tails.", "Red hair and tails.", "Lavender hair and tails.", "Silver hair and tails.", "Pink hair and tails.", "Black hair and tails.", "Teal hair and tails.", "Dark gray hair and tails, red ears."]),
    (2200, "A powerful dragon with two heads, bat-like wings and a tail with a claw at the end. Fire burns in its throats. It has a padlock on its collar and big claws.",
        &["Black scales, golden claws.", "Yellow-green scales.", "Light blue scales.", "Red scales.", "Purple scales.", "Very dark blue scales.", "Dark blue scales.", "Brown scales.", "Yellow scales.", "Very dark red scales."]),
    (2210, "A headless knight in full armor with a flame burning where the head should be. The knight sits on a skeletal dragon steed with a bony tail, and carries a lance and a shield.",
        &["Blue flame, dark red armor.", "Pale green flame, blue armor.", "Blue flame, golden green armor.", "Blue flame, purple armor.", "White flame, dark gray armor.", "Pink flame, red armor.", "Pale green flame, golden armor.", "Orange flame, blue armor.", "Turquoise flame, golden armor.", "Red flame, black armor."]),
    (2500, "A living glass bottle, closed with a cork and with a blank label on its front. It has flat glass arms and a little curl of a leg to hop on.",
        &["Blue glass.", "Dark red-brown glass.", "Green glass.", "Red glass.", "Clear glass, red cork.", "Golden glass."]),
    (2510, "A large, plump fish with an open mouth and round eyes that swims through the air.",
        &["Blue-gray with yellow fins.", "Red.", "Teal with red fins.", "Purple.", "Gray.", "Golden."]),
    (2590, "A small floating figure in a white hooded robe with torn edges. The hood is round like an egg with a red eye on each side, over a pale face with pink eyes. It has little wings and a fluffy tail, and carries a spotted egg in a blue sling.",
        &[]),
    (2600, "A small floating figure in a dark gray hooded robe with torn, purple-lined edges. The hood has a purple eye on each side, over a pale face with pink eyes and a wicked grin. It has little dark wings and a fluffy tail.",
        &[]),
    (2610, "A huge monster in battered gray armor with a wolf-like metal helmet, bared fangs and a mane of long pale feathers.",
        &[]),
];

/// Lucky Boards all use the same egg-shaped rabbit.
const LUCKY_BOARDS: std::ops::Range<i16> = 2520..2590;
const LUCKY_BOARD: &str =
    "A plump, egg-shaped rabbit that stares upwards with its mouth wide open.";
const LUCKY_BOARD_COLORS: &[&str] = &[
    "Gray.",
    "Yellow.",
    "Blue.",
    "Pink-purple.",
    "Green.",
    "Dark blue.",
];

fn class_look(picture: i16) -> Option<(&'static str, &'static [&'static str])> {
    if LUCKY_BOARDS.contains(&picture) {
        return Some((LUCKY_BOARD, LUCKY_BOARD_COLORS));
    }
    CLASSES
        .iter()
        .find(|(id, _, _)| *id == picture - picture.rem_euclid(10))
        .map(|(_, text, colors)| (*text, *colors))
}

/// The colours of a class picture alone, such as "Purple hair, purple scarf."
pub(crate) fn appearance_colors(picture: i16) -> Option<&'static str> {
    let (_, colors) = class_look(picture)?;
    colors.get(picture.rem_euclid(10) as usize).copied()
}

/// What a class looks like in any colour, or a named character.
pub(crate) fn class_appearance(picture: i16) -> Option<String> {
    NAMED
        .iter()
        .find(|(id, _)| *id == picture)
        .map(|(_, text)| *text)
        .or_else(|| class_look(picture).map(|(text, _)| text))
        .map(|text| format!("Appearance: {text}"))
}

pub(crate) fn appearance(picture: i16) -> Option<String> {
    let mut text = class_appearance(picture)?;
    if let Some(colors) = appearance_colors(picture) {
        text.push(' ');
        text.push_str(colors);
    }
    Some(text)
}

/// A character's looks, in the colours it has right now.
pub(crate) unsafe fn character_appearance(character: usize) -> Option<String> {
    appearance(read_i16(character.checked_add(CHARACTER_PICTURE_OFFSET)?)?)
}

/// The class record at a place in the game's character table.
pub(crate) unsafe fn class_record_at(base: usize, place: i32) -> Option<usize> {
    if !(0..CLASS_PLACES).contains(&place) {
        return None;
    }
    read_usize(base.checked_add(CHARACTER_MASTER_TABLE_PTR_OFFSET)?)?
        .checked_add(place as usize * CHARACTER_MASTER_RECORD_STRIDE)
}

pub(crate) unsafe fn class_record_appearance(record: usize) -> Option<String> {
    class_appearance(read_i16(record.checked_add(CLASS_PICTURE_OFFSET)?)?)
}

/// The looks of one of the four colours offered for a new unit.
pub(crate) unsafe fn class_color_choice_look(record: usize, choice: i32) -> Option<&'static str> {
    if !(0..4).contains(&choice) {
        return None;
    }
    let picture = read_i16(record.checked_add(CLASS_PICTURE_OFFSET)?)?;
    appearance_colors(picture - picture.rem_euclid(10) + FIRST_CHOICE_COLOR + choice as i16)
}

#[cfg(test)]
mod looks_tests {
    use super::*;

    #[test]
    fn ranks_share_the_class_picture_and_name_their_own_colors() {
        let first = appearance(1010).unwrap();
        let second = appearance(1011).unwrap();
        assert!(first.starts_with("Appearance: A tough"));
        assert!(first.ends_with("Brown hair, dark red headband and scarf."));
        assert!(second.ends_with("Bright red hair, black headband and scarf."));
        assert!(appearance(1016)
            .unwrap()
            .ends_with("Purple hair, purple scarf."));
        assert!(class_appearance(1016).unwrap().ends_with("a long scarf."));
        assert!(appearance(1219).unwrap().ends_with("lilac leaves."));
        assert!(appearance(2523).unwrap().ends_with("Pink-purple."));
        assert!(appearance(5003).is_none() && appearance(0).is_none() && appearance(-1).is_none());
    }

    #[test]
    fn every_description_is_a_finished_text_and_listed_once() {
        let mut ids: Vec<i16> = NAMED.iter().map(|(id, _)| *id).collect();
        ids.extend(CLASSES.iter().map(|(id, _, _)| *id));
        let count = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), count);
        let texts = NAMED
            .iter()
            .map(|(_, text)| *text)
            .chain(CLASSES.iter().map(|(_, text, _)| *text));
        for (id, _, colors) in CLASSES {
            assert!(matches!(colors.len(), 0 | 6 | 10), "{id}");
            assert!(colors.iter().all(|colors| colors.ends_with('.')), "{id}");
        }
        for text in texts {
            assert!(text.ends_with('.') && !text.contains("  "), "{text}");
            assert!(text.len() < 330, "{}: {text}", text.len());
        }
    }
}
