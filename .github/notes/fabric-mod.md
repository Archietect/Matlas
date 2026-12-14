**Live in Minecraft: edit a singleplayer world with Massif as you play**

Massif's new mod for Fabric (Minecraft 26.3) links the game with Massif. Press G in a singleplayer world and Massif opens on the land around you; from then on every change you make to the map shows in the game about half a second after the stroke, with nothing to export: sculpting, terrains, biomes, structures, water. Only what you changed is written, block for block, and blocks you placed in the game stay. In Live mode each change is written at once, outlined in your colour, and can be undone and redone from the game, in one history with Massif's own; in Preview mode the changes are shown to you only, outlined, until you apply or discard them. New area here moves Massif to where you stand, and Whole world opens it on every chunk the world has saved (16,384 at most, the nearest first), changes far from any player written all the same, their chunks loaded in the background without holding up the game; asked again, it brings only the chunks new or changed since into the map already open, rather than importing the world anew. Only the tiles a change touched are sent to the game, so changes, undo and redo come in sooner. A map made taller than the game's limits is taken by the world once you rejoin it. The game also shows where you look in Massif: a sphere in your colour bearing your name, its eyes turned to the block under Massif's pointer, and on the 2D map the outline of what it shows; Massif in turn shows the game's players as they move, live, in the 3D views with their skin and their pose (walking, crouching, swimming, lying) and on the 2D map by their face, each with their name shortened to fit (far off in a 3D view, a small half-seen head instead, the pointer bringing it back whole with the name); on a server, everyone sees each player's, and an admin's Massif gives the server its height, taken once it restarts. Large changes are written straight into the chunks, as FastAsyncWorldEdit does, so they no longer hold up the world. With **Sync from the world** on in G, what changes in the world (players building, the other players' Massifs) comes back into Massif's map every two seconds, chunk by chunk and never over what you made in Massif since, the world changing by itself (water flowing, kelp growing) left out; and File ▸ Import Minecraft World can keep a map in sync with a world the same way, with no import dialog each time.

**An imported world with water beside an overhang exports again**

Exporting a map brought in from a Minecraft world no longer stops on "attempt to subtract with overflow" where water lies beside a block with nothing under it down to the bottom of the world, such as a ledge over a cave: that water is now worked out as falling to the bottom. The same error kept Massif from opening the land around the player from the game.

**Worlds of Minecraft 26.3 import whole**

File ▸ Import Minecraft World no longer skips most of a world of Minecraft 26.3 as "damaged chunks": a section holding blocks with properties beside blocks without (glow lichen on stone, say) is read again. On a world of 26.3, 1067 chunks around the player came in instead of 16. The import's report now also says why the first damaged chunk, if any, could not be read.

**The 3D view stays over the land**

Turned, moved, wheeled or flown down against the land, the 3D views' camera no longer goes into the ground or under the sea, where it showed the caves through the rock and the sky through the ground: it stays over them, turned up just enough, and rises over a hill behind it. Walking in 3D Sculpt as a ghost still goes through the ground.

**Bedrock under the map in the 3D view**

Seen from under the map, the 3D views show the bottom of the world as bedrock, as the export lays it, where they showed the grass and sand of the tops through the ground, and the caves through holes under the columns that hold some. While the view moves, the bottom and the sides no longer show the sky along the outlines of the caves, and in 3D Sculpt a ghost looking up from the ground no longer sees the grass's top from under it.

**Options in the Massif menu of the game**

The menu the game opens with G has an Options button. Massif can be left closed when the menu opens, to start only when the land is imported, and the land around you can be imported again on every opening. The keys for the menu, for importing the area and for importing the surroundings (the whole world) are picked there; the two import keys are unbound until then.

**A closed game no longer holds up Massif**

The connection to the linked game is made in the background: with the game closed, the interface no longer froze about once a second. It is given up after 5 minutes (Settings > Minecraft Sync > Give up connecting after), and tried again when the game is started again.

**Massif's eye keeps its size**

The eye in the game no longer grows as you move away. Past 512 blocks it shows as a dot in the player's colour under their name. From a 3D view, lines from the eye show what the view sees. Its ring lies on the ground under the leaves, and is left out where the ground is not loaded; the outline of the 2D map's view shows through terrain.

The Massif menu in the game has a colour picker (the square beside its title), a Launch Massif button with a ▼ beside it to set where Massif is, and a shorter World sync button.

Massif's eye in the game is bigger, hidden by what stands before it, and no longer trails a fast camera; its name is readable from afar.

Settings ▸ Minecraft Sync can turn the update limit off (**No limit**).

**Event sync** in the game's Massif menu has Massif's 3D views follow the world's time of day and weather. The menu's Apply, Discard, Undo and Redo sit on one row.

**No wall of water around an imported sea**

In the 3D views the sea beside chunks a map was not given (around the land the game sends) stops at them, where it poured down to the bedrock as a wall of glass, with pale lines over the deepslate.

**A cliff's far side no longer flickers**

In the 3D views, a cliff or the map's own side seen from far off used to speckle with pale pixels while the view moved, each one flipping to a neighbouring column's colour from one frame to the next; it now takes the mean of several columns there, as its top already did.

**The underground of a linked world comes in whole**

Massif opened on the land around you from the game kept block for block only the parts of the underground that held a cave: elsewhere the ground came back as plain stone over deepslate, without its ores, granite or tuff, the deepslate's ragged top a straight line, until a change there brought the real blocks in. All of the underground now comes in as it is in the world (up to the map's 80,000 sculpted chunks, past which only the caves' are).

**The sea ends cleanly at the map's edge**

In the 3D views the sea no longer stands as a wall of glass down the map's sides, over the land seen beyond it and paler where two such walls crossed: where the map ends, the sea shows its surface only.

G and **New area here** bring only the chunks new or changed since into the map already open, as Whole world does, while you stand mostly in the land Massif has: pressed again nearby, the land comes in in a moment instead of being imported anew. While the game receives land, Massif shows how far it is, with a Cancel button.

**Live collab** in the game's Massif menu lets several players draw on the same land from their own Massifs at once: each change shows in the others within a moment, and Undo takes back your own changes only. `massif-cli vcs` keeps a map's versions as Git does, to commit, push to a PostgreSQL server or a shared folder, and pull, merging by 4 × 4 columns where two went on apart.
