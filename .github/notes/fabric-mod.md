**Live in Minecraft: edit a singleplayer world with Massif as you play**

Massif's new mod for Fabric (Minecraft 26.3) links the game with Massif. Press G in a singleplayer world and Massif opens on the land around you; from then on every change you make to the map shows in the game about half a second after the stroke, with nothing to export: sculpting, terrains, biomes, structures, water. Only what you changed is written, block for block, and blocks you placed in the game stay. In Live mode each change is written at once, outlined in your colour, and can be undone and redone from the game, in one history with Massif's own; in Preview mode the changes are shown to you only, outlined, until you apply or discard them. New area here moves Massif to where you stand, and Whole world opens it on every chunk the world has saved (16,384 at most, the nearest first), changes far from any player written all the same, their chunks loaded in the background without holding up the game. Only the tiles a change touched are sent to the game, so changes, undo and redo come in sooner. A map made taller than the game's limits is taken by the world once you rejoin it. The game also shows where you look in Massif: a sphere in your colour bearing your name, its eyes turned to the block under Massif's pointer, and on the 2D map the outline of what it shows.

**An imported world with water beside an overhang exports again**

Exporting a map brought in from a Minecraft world no longer stops on "attempt to subtract with overflow" where water lies beside a block with nothing under it down to the bottom of the world, such as a ledge over a cave: that water is now worked out as falling to the bottom. The same error kept Massif from opening the land around the player from the game.

**Worlds of Minecraft 26.3 import whole**

File ▸ Import Minecraft World no longer skips most of a world of Minecraft 26.3 as "damaged chunks": a section holding blocks with properties beside blocks without (glow lichen on stone, say) is read again. On a world of 26.3, 1067 chunks around the player came in instead of 16. The import's report now also says why the first damaged chunk, if any, could not be read.
