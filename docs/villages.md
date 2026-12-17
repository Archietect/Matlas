# Villages and buildings (preview)

Massif 1.6 brings villages and buildings you place yourself on World's map:
a village laid out on the map by the steps of its pack, its roads drawn
and its districts painted, then its buildings selected and edited one by
one or as a whole. This first
version is a **preview**: the tools, the selection, the Building Designer
and saving are in place, but the blocks a building is made of are a
placeholder — plain walls, floors, windows, a door and a roof per cell —
until the Architecture Packs' generators come. The interface says
**Preview** wherever that is so.

The direction behind it is `docs/villages-design.md`.

## Two tools

Villages take two tools: **Structures** (in **Decor**) places them, and
**Selection** (in **Navigate**, by the hand) selects anything placed: a
house, a road, a village's rallying point, or a structure placed with the
Structures tool (one of the game's, one of your schematics), in a village
or not. Drag it to move it; **R** turns it, **⌘C** and **⌘V** copy and
paste it, **Delete** takes it away, each a step to undo. A rallying point
moved rebuilds its village there. Tool Settings shows the settings of the
tool in hand, or of what is selected.

### Structures: laying a village out

- The Structures tool lists the **Village Packs** on top: first
  **Medieval**, Massif's own pack (a church facing the square, of two
  models, the town hall beside it, a chapel one time in two in villages of
  40 buildings or more, up to four market stalls in rows along the square's free sides; its
  houses are built from cells, timber-framed, of three wealths: poor on a
  cobblestone plinth and middle on stone bricks under oak roofs, rich of
  stone under deepslate tiles with a porch and a lantern; with awnings,
  shutters and flower boxes; their roofs step out every third row and
  meet in valleys; three timber, lime and half-timbered houses built by
  hand among them, three in ten; a forge, a bakery and a mill on high
  ground, a stable on the outskirts, and in larger villages a tavern by
  the town hall, a manor at the edge, one or two watchtowers and a
  fountain in the middle of the square instead of the well), then
  **Japanese** (a village of cherry trees grown round a temple's
  forecourt, its rallying point, the sandō its main road: the hondō
  facing the forecourt, a pagoda beside it, a bell tower, a torii and a
  gate, minka and machiya along the lanes, a tea house, a chōzuya, a
  well, yatai on the forecourt, stone lanterns along the roads),
  then those installed from the Workshop and the folders added with **Add a
  pack…**. Below come
  the game's structures, its villages among them (Plains, Desert, Savanna,
  Taiga, Snowy), placed as one like a temple, then your schematics.
- A click on a Village Pack picks it: Tool Settings lists the steps of its
  layout (see [Village packs](village-packs.md)) as a checklist. No outline
  is drawn first: the first step drawn starts a new village of the pack,
  and the village spreads over what is drawn, 16 blocks round its roads
  and zones. **New village** starts another one.
- The checklist: red, a required step not drawn yet (**Build the village**
  waits for it); yellow, drawn but off the pack's ideal values (main roads
  too close, a district too large, a road across water), which still
  builds; green, done, or made by Massif when left empty; blue, an optional
  step you may add (inner walls, gates, a poor district). A click on a step
  takes it in hand and says what to draw; what is drawn for each step
  shows on the map in the step's colour: roads as lines (main ones wider),
  walls as dashed closed lines, zones painted, a square or a gate as a
  ring.
- With a step in hand the map draws it. A **road**: click its points,
  then click the last one again or press **Enter** (**Esc** drops it); a
  point clicked within 5 blocks of a road or wall already drawn joins it,
  so a lane starts on its main road. **Walls**: click round the area and
  click the first point to close them; points that barely turn are
  dropped, so the walls run in straight lengths. A **zone**: paint it
  with the **Brush** (its size in Tool Settings), in cells of 4 blocks;
  **Shift** or the right button rubs out, and painting over another zone
  takes the cells from it. A **square** or a **gate**: a click places it,
  on a road if near one. The right button on a road, a wall or a point of
  the step in hand deletes it. Each is one step to undo.
- **Build the village** lays the village from what you drew: its roads
  are the main and secondary roads drawn (lanes off the main ones when no
  secondary road is drawn), its squares those placed (else one in the
  middle of the first main road), its ramparts the walls drawn, with a
  gate at each gate placed and wherever a main road goes through. Each
  painted zone builds what its step says: the pack's buildings for that
  zone (a rich district's manors and cathedral, a harbour's houses) only
  there, as tight or airy as it asks, and lanes into the parts of it no
  road comes near. A pack that asks only for a rallying point grows the
  village round it, as far as the pack says: its centre first (a church
  facing the square, a town hall beside it), then lanes winding out of
  the square between them, turning in curves; lanes that would run side
  by side end where they meet. The church and the town hall always stand
  on the square, facing it, even on steep land or over a lane, which
  then goes round them. The square, its corners rounded and its rim
  ragged, lies at the height of the land, graded smoothly, its stalls on
  it at its level. Paths follow the ground, smoothed, a block at most
  from one to the next; every door has a path to it, and each building's
  door stands at the height of the path in front of it, the land under
  the rest levelled. Buildings face the roads on levelled ground, standing
  back a few blocks where a road runs at an angle; props line the roads.
  Buildings outside the walls stay, as a town's suburbs. What it
  lays is the village's own: built again, it replaces it (but for the
  buildings you moved, turned or locked, which stay where you put them),
  and deleting the village takes it away with the land it levelled given
  back. A built village keeps its whole area when a terrain is applied.
  The 2D map draws its streets as pale ribbons three blocks wide.

### The Villages panel

The **Villages** panel (Tools ▸ Villages in the panel menus; it opens by
itself the first time a Village Pack is picked) lists the villages of
Village Packs on the map, each with its pack and where it stands: steps
missing (red), ready to build, or built with its number of buildings
(green). One is **active**, framed in the accent: the steps drawn on the
map go to it, and only its own marks count in its checklist. A click on a
row makes that village active, selects it and glides the map to it;
selecting a village on the map does too. The active village unfolds its
checklist (a step taken in hand is drawn with the Structures tool),
**Build the village** (**Build it again** once built) and a ⋯ menu to
**Rename** or **Delete** it, all in one list: the villages as rows, the
active one's steps as rows under it (a dot of where each stands, how many
or Add), the step in hand's hint one line under its row. **New village**
lists the Village Packs (the last used first) and **Add a pack…**: the pack picked starts an empty village of it,
made active, its first required step in hand (a click on the map places
it); a step that takes only one, placed, hands over to the next required
or suggested one, and picked again, a click elsewhere moves it. A village
of the former example pack, Bourg, keeps what it built and is built with
Medieval when built again. The Structures tool keeps only the schematics (the
game's villages and structures, your own). Glass panes, iron bars, fences
and walls saved without their joins (a script's schematic) are joined to
their neighbours as the game would.

### Building: Selection for buildings

The **Building** tool, beside Structures in the Décor row, is Selection
for buildings alone: a click picks a house or a building of a village
(never a road, a village or a structure), and Tool Settings shows what
Selection shows for it (**Another building**, **As drawn**, **Reroll**,
**Locked**, **Building Designer…**); **Shift R** turns it and **Delete**
takes it away. Selection still selects anything.

### Selection: one piece, or the whole

- A **click** selects one piece: a house, a road, a wall, a square or a
  gate drawn for a village's steps, a building of a game village, a
  structure. A **double-click** selects the whole it belongs to: the
  village of a house or a road, the game village of one of its buildings.
  **Shift**-click adds or takes one out; a drag on free land picks every
  building in its box.
- The **transform box** round the selection: drag inside it to move what
  is selected (a house of a village selected as a whole moves the whole
  village, its roads and zones with it), drag a corner to **spread** the
  buildings apart from its middle, drag the round handle over it to
  **turn** them by quarter turns. Each lands on the land where it ends up.
- **R** (or **Shift R**) turns the selection a quarter; **⌘C** / **⌘V**
  copy and paste it; **Delete** deletes it; **Escape** lets it go.
- With one house selected, Tool Settings shows its name, type, seed
  (**Reroll** draws another), **Locked** and **Building Designer…**; one
  building of a game village shows **Another building**, the variants of
  its pack to swap it for, and **As drawn** to put it back. A structure selected shows
  **Draw it again** and **Take it away**, a game village its size and
  roads. With several, what they share: **Turn**, **Spread**, **Gather**,
  **Lock all**, **Unlock all**.
- A locked building or village is not moved, turned, changed or deleted.
- With nothing selected, Tool Settings lists the map's villages as a
  tree, village, its districts, their buildings, a row clicked selecting
  it.

Every change is one step of World's history: **⌘Z** takes it back.

## The Building Designer

**Building Designer…** opens a window on one building. On the left, the
building's cells floor by floor: pick a **Floor** and a kind of cell
(**Room**, **Canopy**, **Arch**, **Garden**, **Terrace**), click an empty
square to add one, a cell to take it away; the squares under which a
cell stands below are shaded. Under them its **Wealth** and **Seed**. On
the right, the building's blocks on a plate of grass, seen from above at an
angle. **Undo** takes back the window's last change; **Apply to the
building** puts it on the map as one step of World's history; **Close**
leaves the map as it was.

The rooms are laid as a timber-framed house. Cells side by side share the
wall between them, so that a house of n cells is 4n + 1 blocks across (5,
9, 13): always odd, its door, its windows and its ridge on a middle column.
A stone plinth, spruce posts at its corners and wherever two cells meet, a
beam round the top of each storey and round the floor of the one above,
white plaster (or birch) between them with a window in the middle of each
cell's face, a door at the front. Over the top cells stands the roof by the
Medieval rules: one spruce eave row a block out, then deepslate tiles up to
a slab at the apex, over each rectangle of the top cells along its longer
side. It runs over the gables, and a block out from each a spruce barge
board of stairs stacked bottom and top up the slope ends in a slab over an
upside-down stair; the gables under it are timber, a spruce post in the
middle. A wing that meets the rest of the house has its ridge away from it
and no gable on that end; a wing under a higher storey meets its wall.
Wealth 4 and up builds a stone ground floor.

## On the map and in 3D

The 2D map draws each village's outline and name, its districts dashed,
each building's footprint with a dot at its door, and the walls. Each
building and wall is built into blocks — a structure of its own — which
the 2D map, the 3D view and the export show like any structure, and which
follow it whenever it changes.

## Apply

Applying a terrain graph leaves placed buildings alone: the land under each
building and wall is kept, with a fade of 6 blocks round it so that no step
shows at its edge. A **locked** village keeps its whole area, the land
between its houses too; an unlocked one keeps only what is built.

## The Asset Library

The Asset Library's **Villages** tab lists what these tools use: the
Village Packs (the game's, and those installed), the Architecture Packs
(Massif Preview, and those installed) and the Structures installed.

## Saving

Villages, districts, buildings and walls are saved in the `.massif` file
with the map. A map saved before keeps opening as it was; a map with
villages opens in an older version without them.
