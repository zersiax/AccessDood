# AccessDood

AccessDood makes Disgaea 5 Complete, the PC version from Steam, playable with a screen reader. It reads menus, dialogue, shops and battles aloud and in braille. It also helps you find your way around, and tells you what an attack will hit before you commit to it.

This page is the full manual. You don't need to know the game to follow it. A copy is installed as `README.md` in the `AccessDood` folder inside the game folder.

Most of the game is covered, but not every screen. See [What is not covered yet](#what-is-not-covered-yet).

## Contents

- [What you need](#what-you-need)
- [Installing](#installing)
- [Your first start](#your-first-start)
- [What kind of game is this?](#what-kind-of-game-is-this)
- [The game's own keys](#the-games-own-keys)
- [AccessDood's keys](#accessdoods-keys)
- [Menus and dialogue](#menus-and-dialogue)
- [Getting around the hub](#getting-around-the-hub)
- [Shops and services in the hub](#shops-and-services-in-the-hub)
- [Battles](#battles)
- [What things look like](#what-things-look-like)
- [The Attack Footprint Explorer](#the-attack-footprint-explorer)
- [Reading a character's Status screen](#reading-a-characters-status-screen)
- [The Item World](#the-item-world)
- [The Chara World](#the-chara-world)
- [The Strategy Assembly](#the-strategy-assembly)
- [Reincarnation](#reincarnation)
- [What is not covered yet](#what-is-not-covered-yet)
- [When something goes wrong](#when-something-goes-wrong)
- [Updating and uninstalling](#updating-and-uninstalling)
- [Linux and Steam Deck](#linux-and-steam-deck)
- [Credits and licence](#credits-and-licence)

## What you need

- Disgaea 5 Complete from Steam, on Windows 10 or 11, 64-bit. Linux is experimental and has [its own section](#linux-and-steam-deck).
- A screen reader. NVDA works best. JAWS and other screen readers are supported too, but have had less testing. If no screen reader is running, a Windows voice is used.
- A keyboard. You can play the game itself with a controller, but the mod's own commands are on the keyboard.

AccessDood reads the game's text in the language you play in. The phrases it adds itself, such as "Reachable" or "Treasure chest", are in English.

## Installing

Close the game first, whichever way you choose.

### With the installer

1. Download `AccessDood-Installer.exe` from the [latest release](https://github.com/zersiax/AccessDood/releases/latest).
2. Run it. Windows may say it doesn't recognise the program, because the installer isn't signed. If so, choose "More info", then "Run anyway".
3. The installer looks for the game in your Steam libraries and reads out what it found. Press Enter to install. If it didn't find the game, type the game folder or use the Browse button. The right folder contains `disgaea5.exe`.
4. Wait for the message that AccessDood is installed.

### With the Accessibility Mod Manager

If you use the [Accessibility Mod Manager](https://github.com/RealAmethyst/AccessibilityModManager), add the Zersiax source, then install AccessDood under Disgaea 5 Complete.

### By hand

1. Download `AccessDood-v` followed by the version number and `.zip` from the [latest release](https://github.com/zersiax/AccessDood/releases/latest). The files with `amm` in their name are for the mod manager.
2. In Steam, open the game's Properties, then Installed Files, then Browse. This opens the game folder.
3. If that folder already has a file called `dinput8.dll`, it belongs to another mod. The two can't be used together.
4. Extract everything from the ZIP into the game folder, so that `dinput8.dll` sits next to `disgaea5.exe`.

## Your first start

1. Start your screen reader.
2. Start the game from Steam as usual.
3. After a few seconds you should hear "AccessDood" with its version number and "is ready".

If you hear that AccessDood is off because it does not support this version of Disgaea 5, the game was updated and the mod needs an update too. The game still works, without speech.

On the title screen, use W and S to move through the menu and K to choose. New Game starts the story.

## What kind of game is this?

Disgaea 5 is a turn-based strategy role-playing game with a lot of comedy. You lead Killia and a growing army of demons from world to world. These worlds are called Netherworlds.

You will spend your time in three kinds of place:

- **Story scenes.** Characters talk. Press K for the next line.
- **The hub, called the Pocket Netherworld.** This is your home base. You walk around it, talk to shopkeepers, buy equipment, heal your team and recruit new characters. You leave for battle by talking to the Dimension Guide.
- **Battles.** These take place on a map made of square tiles, a little like chess. Your side moves and attacks, then the enemy does. There is no time limit, so you can take as long as you like.

Some words you will hear often:

- **HP** is health. A character who runs out of HP is out of the battle.
- **SP** is what special skills cost to use.
- **HL** is money.
- **Mana** is earned by each character separately. It buys new skills and is used to propose changes in the Strategy Assembly.
- **Base Panel** is the tile your characters come out of at the start of a battle.
- **Geo Panels** are coloured tiles with special effects, good or bad, for whoever stands on them.
- **Evilities** are passive abilities.
- **Overload** is a powerful ability that some characters can use when they are in Revenge mode. The Revenge Gauge fills when allies get hurt.

It is normal in this series to replay earlier maps to grow stronger. Characters can reach level 9999, so don't worry about doing it "right".

## The game's own keys

These are the game's standard keyboard controls. You can change them in the game's settings. If you do, use your own keys wherever this manual names one of these.

**Everywhere**

- W, A, S and D: move, or move through a menu.
- K or Enter: confirm, talk, or next line of dialogue.
- L or Escape: cancel or go back.

**In the hub**

- Space: jump.
- I: open the main menu, with your characters, items, saving and settings.
- Q and E: turn the camera.

**In story scenes**

- P: skip the whole scene.
- Left Control: hold to run through messages quickly.

**In battle**

- W, A, S and D: move the cursor one tile.
- K: select a character, tile or command.
- L: go back a step. This also undoes a move.
- I: open the battle menu, which has Execute and End Turn.
- Z: jump to the next of your own characters.
- X: jump to the next enemy.
- J: hold it on one of your characters and press a direction to turn that character. On Attack in the command menu, it switches to the character's other weapon.
- F: show or hide the Geo Panel display.

**In the Strategy Assembly room**

- I: open the voting menu.

## AccessDood's keys

- Z and X: in battle, go through allies or enemies. These are game keys, but AccessDood sorts them nearest first and makes them work [while you choose a target](#attacking) too.
- F1: in battle, repeat [what happened](#what-happens-on-the-map) since your last order. Shift+F1 goes back through it one result at a time. In the rest areas of the [Item World](#the-item-world), F1 repeats where you are and who is there.
- F1, F2 and F3 on the detailed [Status screen](#reading-a-characters-status-screen): read parts of it.
- F4: how much HL you have.
- F5: how much Mana the current character has.
- F6: turn reading of voiced dialogue off or on.
- F10: in battle, switch between short and detailed tile descriptions.
- F11: next place or person in the hub, or next unit in battle. Shift+F11 goes back.
- F12: more about whatever is selected, including [what a character looks like](#what-things-look-like). In the hub, go straight to what you chose with F11. While you aim a special skill, open the [Attack Footprint Explorer](#the-attack-footprint-explorer).
- G: in the hub, start or stop guided walking to what you chose with F11. In battle, hear about the [Geo Panels](#geo-panels-and-marked-tiles) on the map. In the [Chara World](#the-chara-world), hear where you are and what is ahead.
- H: in the hub, list what is near you. Shift+H turns walking narration off or on.
- T: read all the text on the screen. Shift+T repeats the last thing AccessDood said.
- V: hear what the [place you are in](#what-things-look-like), or the stage you are choosing, looks like.
- Shift+V: turn [descriptions of skills](#what-things-look-like) in battle on or off. They are off until you turn them on.

The mod remembers what you chose with F6 and Shift+V the next time you start the game. What you switch with F10 and Shift+H goes back to normal.

## Menus and dialogue

You don't need to press anything to have menus read. Move through a menu and each item is read, with its price, level, amount or description where it has one.

- Press **F12** for more about the current item. For a weapon or other item, that means its full details. This works in the shops, on the Equip screen, in the Items screen of the main menu and in the item list during battle.
- Yes or No questions are read together with the answer you are on.
- On the Equip screen, choosing a slot opens a list of items that fit it. After each item's name you hear how the character's stats would change with it, for example "DEF 20 to 24". Stats that stay the same are left out. If you have none to spare, the mod says so. Careful: confirming in that empty list takes off the item the character is wearing.
- Dialogue is read as it appears, including tutorials and shopkeepers' greetings.
- Some chapters open or end with a few lines of story on the screen. These are read too, if the game is set to English.
- In conversations, the name of the character who is speaking comes before each line. The game shows a portrait instead of a name, so in a few places, where the portrait could be anyone, you hear only the line.

Many story scenes have voice acting. If you'd rather listen to the actors, press **F6**. The mod then stays quiet when a line has a voice, and still reads every line that doesn't. Press F6 again to have everything read. Your choice is kept until you change it.

If a screen is silent or only partly read, press **T**. It reads all the text on the screen from top to bottom. It can't read words that are part of a picture.

## Getting around the hub

The hub is an open area with characters and shops around it. There are four ways to deal with it. Use whichever you like.

### Go straight there

1. Press **F11** to move through the hub: first the shops and residents, then other people standing around, then things to look at, such as a portrait or a request board, and last the treasure chests. Shift+F11 goes back.
2. When you hear the one you want, press **F12**. The shop or conversation opens at once, without walking.

This is the quickest way, and a good one to start with. Treasure chests can't be opened like this. You have to walk to those.

### Be guided there

1. Choose a destination with **F11**.
2. Press **G**. You hear which keys to hold and for how many steps, for example "W, 8 steps". A step is one tile.
3. Hold the keys you are told. Some directions need two keys at once, such as "A and S together".
4. The next turn is called slightly before you reach it, so you have time to react.
5. When you hear "Jump", keep holding the direction keys and press Space.
6. When you hear "Stop" with the name of your destination and "Press K", let go and press K.

Things to look at only answer from some sides. If K does nothing there, press F12 instead.

If you stop along the way, you are told once what to do from there. If you walk a little too far, you hear "Not quite there" and which key to tap. Press G again to end the guidance.

Turning the camera with Q or E changes which way the keys take you. The mod follows the camera: it always names the keys that are right for where the camera points now, and if you turn it while being guided, it says "Camera turned" and gives you the way again.

### Explore on your own

As you walk, you hear:

- the names of characters and shops you pass;
- "press K" when you are close enough to talk;
- "Wall" when something stops you;
- "Ledge" when a jump would get you up.

Press **H** to hear the five nearest characters, shops or chests, with the keys that lead towards each one and roughly how many steps away it is. That is a straight line, so there may be something in between.

Press **Shift+H** to turn this narration off or on.

### Treasure chests

Chests you haven't opened yet are at the end of the F11 list, and also show up when you press H. Choose one with Shift+F11, press G to be guided there, then press K.

Some chests stand right beside a shopkeeper. Choosing the chest with F11 first makes sure K opens the chest instead of starting a conversation.

### News

The hub shows scrolling news headlines. They are read when you stand still and nothing else is being said. Shift+H turns them off together with the walking narration.

## Shops and services in the hub

More of these open up as the story goes on. The most useful early ones are:

- **Dimension Guide:** takes you to battles. Choose a Netherworld, then a stage.
- **Weapon and armor shops:** buying and selling. You hear prices, and F12 gives an item's full details. After you choose something to buy, the game asks how many: move up or down to change the amount, and you hear the amount and the total price.
- **Hospital:** heals your team for HL. Visit it after every battle. It also gives prizes for how much you have been healed.
- **Quest shop:** gives you tasks with rewards. Each quest is read with what it asks for and what you get.
- **Recruiter:** creates new characters. Each step is read: class, name, talent, stats, colours and the summary. F12 gives the full details of a class.
- **Skill Shop:** spends a character's Mana on stronger skills and new Evilities. It has [its own section](#the-skill-shop).
- **Innocent Shop:** moves Innocents, the small helpers that live inside items, from one item to another. It has [its own section](#the-innocent-shop).
- **Item World:** lets you go inside an item and fight there to make it stronger. It has [its own section](#the-item-world).
- **Strategy Assembly:** where you propose changes and vote on them. It has [its own section](#the-strategy-assembly).

The Cheat Shop, Squad Shop, Trophy Shop, Special Content Shop, Innocent Warehouse and Farm, and Netherworld Edit purchases are also read.

To change what a character wears, press I for the main menu, then go to Characters. When you sort the list of items, you hear the new order. Saving is in the main menu too.

### The Skill Shop

Choose what to do, then choose a character. You hear each character's name and Mana. F12 gives their stats, the Evilities they have equipped, and the others they own.

- **Strengthen Skill:** each skill is read with the SP it costs to use, its enhancement level, the Mana the next level costs, the tiles it hits and how far it reaches. After you choose a skill, each option tells you how the SP cost would change. F12 adds what the skill does.
- **Learn Evility:** lists the Evilities the character can learn and does not have yet. You hear the name, the Mana cost, the slot cost and what it does. The slot cost is how much room it takes when equipped.
- **Convert Evility:** turns an Evility the character owns back into Mana. You hear how much Mana it gives.

In the Evility lists, F12 also tells you which Evilities the character has equipped and which others they own. When you switch the category, the order of the list or the character details on screen, the mod reads the change.

### The Interrogation Room

You can capture enemies in battle once you have a Capture Squad. Here you question those prisoners and decide what happens to them. You need characters in the Interrogation Squad, which you set up in the Squad Shop.

- **Interrogate:** choose a prisoner, then a method. The aim is to bring the prisoner's SP down to 0. Each method works against one of the prisoner's stats, and you hear which one and how much of it they have. Methods work best against a low stat. Special is the squad leader's own method, and it is stronger.
- You can only interrogate a few times before you have to fight another battle. You hear how many interrogations are left when you choose a method and after each one.
- **Solicit, Extract and Make Citizen:** what you can do with a prisoner once they have been interrogated. Solicit makes them an ally, Extract turns them into an item that raises stats, and Make Citizen lets them live in your hub. After Extract or Make Citizen, the prisoner is gone from the list.

F12 gives the full stats of the prisoner you are on. When you switch the details on screen, the mod reads the new page.

### The Innocent Shop

In the item list, you hear each item with all its Innocents: name, strength, and whether they are subdued. F12 gives the item's full details. Confirm an item to move through its Innocent slots one by one.

To move an Innocent, confirm its slot, move up or down to another slot, and confirm again. Only subdued Innocents can be moved. The Innocent Warehouse, where you can keep Innocents outside of items, is read in the same way.

## Battles

### The basics

A battle goes like this:

1. Select the Base Panel and send out characters. You can have up to ten on the map.
2. Select a character, choose Move and pick a tile.
3. Select the character again and choose Attack, a special skill or an item, then pick a target.
4. Do the same for your other characters.
5. Press I and choose **Execute** to carry out the attacks you have lined up, or **End Turn** to do that and hand over to the enemy.
6. Repeat until every enemy is gone.

Attacks don't happen until you choose Execute or End Turn.

### Finding your way on the map

Every tile has two numbers. A and D change the first, and W and S change the second. As you move the cursor you hear the tile's numbers and what is on it. For a character or enemy you hear the name, then HP, then any ailment such as "poisoned", then which way they face.

- **Z** and **X** jump to your own characters and to enemies, and to their Base Panels. In the Item World, Z also stops at the Skip Gate. The nearest comes first, counted in tiles from where you started pressing. Move the cursor yourself to start again from there. The keys also work while you choose where to move or throw, or [who to target](#attacking); there, distances count from the character who is acting.
- **F11** and Shift+F11 go through all units without moving the cursor. **F12** then gives that unit's details.
- **F10** switches between short and detailed descriptions. The detailed ones add height and full information about whoever is on the tile.

### Poison sea

In some battles the low ground is flooded with poison. Everyone who stands in it at the end of a turn is poisoned, except those who fly. Tiles in it are read with "Poison sea", also while you choose where to move or throw.

### Geo Panels and marked tiles

Geo Panels are coloured tiles. Geo Symbols are objects that stand on them, and a symbol gives its effect to every panel of the colour it stands on. If you destroy a symbol, those panels take on the symbol's own colour.

Press **G** to hear every colour on the map: what it does, how many panels it has, and how they lie. Panels that touch are one area, and each area is described as a line, a full block or a spread between two tiles, nearest first. After that come the symbols, with their position, their effect, and which panels change colour if you destroy them. To hear an effect explained, move to the symbol or to an empty panel, or choose the symbol with F11, and press **F12**.

Some effects keep characters off a panel. When you choose where to move, those tiles are read with the game's own reason, such as "The No Entry effect is preventing entry!"

Some Netherworlds aim effects at certain tiles. Those are read with "Within Netherworld Effect Area". G names the Netherworld effect that is active, explains it, and lists those tiles at the end.

### Moving

After choosing Move, each tile tells you whether you can go there: "Reachable", with the cost or how much movement you have left, or "Out of movement range". Tiles where you can't stop are named as well.

### Attacking

Move to Attack in the command menu to hear which weapon the character will use. A character can also carry a sub weapon. If they do, you hear its name and the key that switches to it: **J**, unless you changed the game's keys. Press that key while you are still on Attack. You then hear "Switched to" and the weapon you attack with from now on.

A normal attack only offers the targets the character can hit from where they stand. If there are several, you hear for example "1 of 3" at the end. Press **W** and **S** to go through them.

When you choose a target you hear who it is, their HP, the chance to hit, and how much damage to expect. For healing skills you hear how much is healed.

Press **X** to go through the enemies and **Z** to go through your own characters:

- When you use a special skill or item, move, lift or throw, the cursor jumps to them. You then hear the same as when you move there yourself, including whether they are in range.
- With a normal attack, your target changes to them. Those you can attack come first. After them come the others, with "Can't be attacked from here"; your target then stays as it was.
- With skills that always start from the character using them, the cursor stays where it is and you only hear who and where they are. Use the direction keys to aim.

If a special skill can't reach a tile, you hear why: how many tiles too far it is, or that the skill only works in straight lines. When you start aiming a skill that can be aimed at other tiles, you hear its range.

Many special skills hit several tiles at once. You hear the shape of the area, how many tiles it covers and who is in it. To check the area tile by tile, use the [Attack Footprint Explorer](#the-attack-footprint-explorer).

### Lifting and throwing

Your characters can pick up others and throw them. It is an important trick for crossing gaps and covering distance. You hear whether a landing tile is in range, blocked or too high.

Units who carry each other form a tower on one tile. When you choose where to move, "Forms a tower" means your unit can move onto the unit there. The one at the bottom gives the orders. AccessDood reads a tower with its size, then everyone in it from bottom to top. If you reach one of its members with F11, for example, you hear their place in it, such as "Top of a tower of 7".

Some special skills need a tower of at least three. Their names start with "Tower", and AccessDood adds how many units your tower has. Tower Move and Tower Lift also need a humanoid at the top, not a monster. If a monster there is what blocks them, you hear its name.

### What happens on the map

You also hear:

- when the enemy's turn starts, and when it is your turn again;
- damage, healing and defeats, with who did it and which skill they used, and whether it was a critical hit;
- attacks that miss;
- poison damage, and ailments such as poison, sleep or paralysis when they start and end;
- your characters' new levels, their weapon mastery and skills going up a level, and aptitudes that go up;
- where enemies move to;
- how full the Bonus Gauge is when it changes, each Bonus you reach with its prize, and your rewards at the end. Beating enemies in style fills this gauge, and the more it fills, the more prizes you get;
- Geo Panel effects on the tiles you visit.

A lot can happen in a row, and pressing a key cuts off what is being read. Press **F1** to hear everything since your last Execute or End Turn again, including the enemy's turn. Press **Shift+F1** to go back one result at a time, starting with the latest.

## What things look like

AccessDood can describe what characters, places and skills look like. You only hear these descriptions when you ask for them.

- **Characters.** F12 on a character ends with their appearance: face, hair, clothes and colours. This works in battle, in the Recruiter and Reincarnation for every class, on prisoners in the Interrogation Room, and in the Squad Shop. On the detailed Status screen, it comes at the end of the first page. In the Recruiter, you also hear what each colour changes when you choose one.
- **Places.** Press **V** to hear what the map around you looks like, in the hub, in battle and in the rest areas of the Item World. When you choose a stage at the Dimension Guide, V describes that stage, so you can hear where you are going before you leave. The floors of the Item World are put together at random and have no description.
- **Skills.** Every special skill has its own little show, and some are very long and very silly. Press **Shift+V** to turn descriptions of skills on. From then on, when anyone uses a special skill in battle, you hear what happens on the screen as the attack plays. The damage is read after it. To cut a description short, press the key that silences your screen reader, usually Control. Shift+V turns descriptions off again. If you have switched attack animations off in the game, there is nothing to see, so there is no description.

The descriptions are in English, whatever language you play in.

## The Attack Footprint Explorer

Special skills can have odd shapes, such as a ring, a fork or a line with gaps. The explorer lets you feel out the shape with a cursor of its own. The real target doesn't move.

1. Choose a special skill or Overload. The game asks where to use it.
2. Press **F12**. You hear how many tiles are affected, and the game's controls are paused.
3. Move with W, A, S and D, the arrow keys, or a controller's D-pad. Each tile tells you whether it is affected, who stands there, and whether the game counts them as a target.
4. Press K, or A on a controller, to go back to the middle.
5. Press L, Escape or F12, or B on a controller, to close the explorer. Let go of all keys, and the game takes over again.

You can explore one tile beyond the area on each side, which makes the edges easy to find.

## Reading a character's Status screen

The Status screen has everything about a character. Its pages are read as you move through them. On the first page:

- **F1** reads the stats.
- **F2** reads resistances and aptitudes. Aptitudes show how much a character gets out of the stats on equipment.
- **F3** reads weapon mastery.

The Class page lists each class with its mastery rank and how close the character is to the next one. Fighting raises the rank of the character's class. A new rank raises aptitudes and unlocks a stronger version of the class.

## The Item World

Every item has a world inside it. You fight your way through its floors, and the item gets stronger as you go.

- On each new floor you hear its number, where the Skip Gate is, and the item's level with what it gained on this visit. Standing on the Skip Gate takes you to the next floor.
- When the item levels up in the middle of a floor, you hear its new level.
- Press **G** in a fight to hear the floor and the item again. The [Geo Panels](#geo-panels-and-marked-tiles) follow after that.

Between some floors you come to a rest area, where you can walk around and talk to people as in the hub. Sometimes you are sent to the Innocent Town instead, which works the same way. F11, F12, G and H work in both, and **F1** repeats where you are, the item and who is there.

## The Chara World

The Chara World is a board game that trains one character. You stop the slots to get a number of steps, walk that many spaces, and the space you end on does something to you. Reach the goal before you run out of turns. You can't turn straight back, except to undo a step you just took.

- When the slots stop you hear how many steps you have, which spaces each direction key leads to, how far the goal is and how many turns are left.
- With every step you hear how many steps are left and which key to press next. Where the way splits you hear what each key leads to.
- While you view the map, each tile is read with what the space does, how many steps ahead it is, and who stands on it.
- **G** tells you all of this at any time, with the nearest space of each kind ahead of you and the others on the board.

The keys named are the ones for the way the camera is turned now.

## The Strategy Assembly

Here you propose a bill, such as better goods in the shops or stronger enemies, and a room full of senators votes on it. Every senator has an opinion. You can change it with gifts.

1. Talk to the Assembly's shopkeeper in the hub and pick a character. The bill costs that character's Mana.
2. Choose a bill. You hear its name, its cost, the Mana your character has, and a description. F12 repeats it. Some bills open another list first, such as the sub classes you can pick from. There, F12 gives the full details of a class.
3. When you enter the Assembly room, you hear the bill and how many senators lean towards yes or no. Press **F11** to go through the senators. You hear each one's name and class, how likely they are to vote yes, and what they would like to be given.
4. Press **F12** to offer the chosen senator an item. Let go of the movement keys first. Each item in your list tells you how that senator would react. After a gift you hear the senator's new opinion.
5. Press **I** for the menu with Begin the Vote and Exit the Assembly. After the vote you hear the result, with the votes for and against. Some senators' votes count for more than others.

If the vote fails, you may be able to give up, pay, or persuade the senators by force. That last one is a battle. On the payment screen you hear the amount you are offering, your HL and the chance of approval as you change it.

## Reincarnation

Reincarnation starts a character over at level 1, with bonus points to spend on better stats. You reach it through the [Strategy Assembly](#the-strategy-assembly). It is a series of steps, all of them read: class and rank, name, capability with its Mana cost and bonus points, the stats to put the points in, and depending on the character an element, personality and color.

In the class list, left and right change the class, up and down its rank, and F12 gives the full details of the class.

At the end you hear a short summary and choose Yes or No.

## What is not covered yet

- Some screens are silent or only partly read, among them the Data Shop's record pages and Nether Research details. Press T there.
- Placing objects in the Netherworld Editor isn't supported.
- Objects in the hub that the mod doesn't recognise aren't named.
- Movies and pictures in story scenes aren't described.
- The Chara World, the Innocent Town and the Innocent Farm have had little testing, so expect some rough edges there.

## When something goes wrong

**There is no speech at all.** Check that your screen reader was running, and that `dinput8.dll`, `d5_accessibility_payload.dll` and `prism.dll` are in the same folder as `disgaea5.exe`. Running the installer again and choosing "Reinstall all files" repairs a broken installation. Some antivirus programs remove such files, so look in its quarantine too.

**You restarted your screen reader while playing.** Speech comes back by itself within about ten seconds of play.

**You hear that some of the game's text files could not be read.** In Steam, open the game's Properties, then Installed Files, and choose "Verify integrity of game files".

**Something is read wrongly or not at all.** Please [report it](https://github.com/zersiax/AccessDood/issues). Say which screen you were on, what you pressed, what you heard and what you expected. Attach `d5_accessibility_payload.log` from the game folder. The log is replaced at each start, so if you have started the game again since, attach `d5_accessibility_payload.previous.log`. Logs contain text from the game and technical details, and stay on your computer unless you send them.

## Updating and uninstalling

**To update,** close the game and run the new installer, or update in the mod manager. By hand, extract the new ZIP over the old files.

**To uninstall,** run the installer and choose Uninstall, or use the mod manager if you installed with it. By hand, delete these from the game folder:

- `dinput8.dll`
- `d5_accessibility_payload.dll`
- `prism.dll`
- the `AccessDood` folder
- any files whose names start with `d5_accessibility`

Your saves are never touched.

## Linux and Steam Deck

Linux support is experimental, and nobody has confirmed yet that it works with the full game. If you try it, please [report how it goes](https://github.com/zersiax/AccessDood/issues).

You need Orca 49 or newer. Install AccessDood with the Linux version of the [Accessibility Mod Manager](https://github.com/RealAmethyst/AccessibilityModManager). It sets up what Steam needs to load the mod. Then start Orca, and start the game from Steam.

The mod's commands need a keyboard. On a Steam Deck, connect one, or assign the keys in Steam Input.

## Credits and licence

AccessDood is released under the [MIT License](LICENSE). Speech and braille use [Prism](https://github.com/ethindp/prism) by Ethin Probst. See [the third-party notices](THIRD_PARTY_NOTICES.md).

If you want to build the mod yourself, see [DEVELOPING.md](https://github.com/zersiax/AccessDood/blob/main/DEVELOPING.md).

This is an unofficial fan project. It is not affiliated with or endorsed by Nippon Ichi Software or NIS America, and contains no game files.
