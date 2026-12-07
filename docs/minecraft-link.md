# Live in Minecraft

Massif's mod for Fabric links a singleplayer world with Massif: press **G** in the game, Massif opens on the land around you, and what you change in Massif shows in the game as you make it. Sculpt, paint terrains and biomes, place structures, flood a valley: the world takes it once the stroke is done, about half a second later, without exporting anything yourself.

## Setting it up

1. Install the mod (`fabric/`, built with `gradlew build`; the jar is in `fabric/build/libs`) with Fabric API, for Minecraft 26.3.
2. Open a singleplayer world and press **G** (Options ▸ Controls ▸ Key Binds ▸ Massif to change it).
3. The first time, the game asks where Massif is: **Find Massif…** and pick `Massif.exe` (on a Mac, `Massif.app`). It is kept in `config/massif.json`; setting `MASSIF_EXE` does the same.

Massif opens in its own window on the 33 × 33 chunks around you (528 × 528 blocks), read as **File ▸ Import Minecraft World…** reads them, with what stands on the ground and the underground kept block for block. Keep both windows side by side: the game keeps running while you work in Massif (its pause on lost focus is off while linked, and back as it was once you leave the world).

## What G shows

- **Mode: Live**: each change made in Massif is written into the world at once, and outlined in green for a few seconds. **Undo** and **Redo** step Massif's own history, as Ctrl+Z and Ctrl+Y in Massif do, and the world follows: the game and Massif keep one history. With Massif closed, **Undo** puts back the last change written (the last 50 are kept).
- **Mode: Preview**: Massif's changes are shown to you only, outlined in blue, and the world keeps its blocks: walk around them, then **Apply** writes them into the world (one change to undo), **Discard** shows the world as it is again. Going back to Live applies them.
- **New area here**: Massif moves to the land around where you stand now. The map in Massif is replaced without asking when everything in it was sent to the game.
- G again, or **Back to game**, closes the screen; the link stays.

## Massif's eye

While linked, the game shows where you look in Massif: an orange sphere bearing your name, its two eyes turned to what Massif looks at, and an arrow to the block under Massif's pointer. On the 2D map, the eye stands above the middle of the view, as high as a camera seeing all of it (up to 320 blocks over the ground), and the outline of what the map shows lies on the land, with lines from the eye to its corners. In a 3D view, or Sculpt 3D, the eye is the view's camera, walking included. It follows the view the pointer was last over, and glides as you pan, zoom and turn. It grows with the distance, so it stays in sight from afar, and its name shows through the land. Massif closed, it is gone after a few seconds.

## What comes into the world

Only what Massif changed. Massif exports the land as it first read it, then the map after each change, and the game compares them block by block: whatever tool made a change, it comes in exactly, and nothing else is touched, not even what Massif's import and export round off (the same both times). Blocks you placed in the game meanwhile stay, unless Massif changes the same block.

- **Blocks** are written as terrain, without the side effects of a player placing them: no water flowing into lowered ground, no sand falling.
- **Biomes** are written with the blocks, section by section, and the game shows them at once.
- **The world's height**: when the map's build limits go past the game's (Massif's height settings), its data pack is put into the world, and the screen offers **Rejoin to take Massif's height**. The world is saved and opened again with the new limits, and what Massif built past the old ones comes in then.

## Limits

- Singleplayer only, and the Overworld, the Nether and the End as the player stands in them.
- A chest, a sign or another block that holds data comes in empty.
- In Preview, chunks the game unloads and loads again (far away and back) show the world's blocks until the next change.
- Biomes are not part of the preview: they come with Apply. A new height is taken by the world in either mode, once rejoined.

## How it works

The game and Massif share a folder, `massif-link` in the game's folder. **G** saves the world, writes `request.massiflink` there (the world's folder, the dimension, the chunks around the player and the game's version) and opens Massif on it, or a Massif linked already sees the file change. Massif imports the area, exports it untouched to `base-<seq>`, and from then on exports the map to `sent-<seq>-<n>` each time it rests after a change, writing `sent.json` to name it. The game compares each send with the one before (the first with the base): the sections whose blocks or biomes differ are read, and only the blocks that differ are written, on the server's thread. The game's Undo and Redo write `history.json` (`seq`, and `back`: the undos less the redos asked), and Massif steps its map's history by the difference; the change then goes to the game as any other. Massif also writes `view.json` as its view moves (ten times a second at most, and every two seconds besides): the eye, the point looked at and the blocks the 2D map shows; the game draws the eye from it, and takes Massif for gone once it is five seconds old. See `crates/massif-app/src/game_link.rs` and `fabric/src/main/java/massif/mod/`.

`fabric/src/gametest` drives a real client: it writes sends as Massif does and checks Live, Undo, Preview and Apply. With `MASSIF_CLI` (and `MASSIF_JAR`, the game's jar) set, it also has Massif's command line import the world and export it: exported as it is, it must change nothing, and a desert pyramid placed by Massif must come in. `gradlew runClient` opens this repository's Massif (`target/debug`).
