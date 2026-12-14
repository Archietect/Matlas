# The README's figures

## README artwork

The README uses `massif-light.svg` and `massif-dark.svg` in `docs/assets/`.
Both contain the orange menhir and outlined lettering on a transparent
background. Keep their view boxes identical so the page layout stays the
same when the theme changes. The three workspace screenshots link to the
full-size images in `docs/assets/workspaces/`.

## Previous banner

The older `hero-dark.svg` and `hero-light.svg` banners cycle through five
landscapes at night or dawn. The following commands regenerate those
banners without changing the current README artwork.

```bash
python3 docs/assets/src/hero.py            # both themes, into docs/assets
python3 docs/assets/src/hero.py --at 1.2   # frozen 1.2 s in, to look at it
```

It needs Pillow, and reads the scenes from `backdrops/` here (the home screen
showed them before its waves),
their `_relief` layers (the land cut out, for the dawn) from `scenes/` here.

## Animated figures

The isometric line drawings follow the style of
[Hairline](https://lucasmarkes.com/lab/hairline). Each figure comes in two
files, `<name>-light.svg` and `<name>-dark.svg`. Use `<picture>` and
`prefers-color-scheme` to select the matching theme.

Their background is transparent: the solids are filled with the colour of
GitHub's page (white, or `#0d1117`) so that what is behind them stays hidden.
They move with SMIL animations alone, so they play inside an `<img>`.

| Figure | What it shows |
|---|---|
| `mark` | Massif's voxel peak rising out of its slab, once |
| `brush` | A brush raising a ridge across a massif, then the stroke undone |
| `islands` | Two islands of rock floating over a field of columns |
| `graph` | Pulses running through a terrain graph to its output |
| `rivers` | A river found from its source down a valley to the sea |
| `blocks` | Six of the game's blocks, picked one after another |
| `roads` | A road graded through hills, humps cut and hollows filled |
| `select` | A selection drawn on a field: only the columns inside rise |
| `relief` | A flat field rising into the relief of a real range |
| `water` | A river coming down a valley in steps: the pools fill, the water falls over each step, and holds |
| `flood` | A click in a hollow: the water rises to the lowest point of its rim, which lights |
| `mods` | A mod's jar opens and its blocks come out, one after another, to their places |

`water`, `flood` and `mods` show what Massif 1.0, the Aquatic Update, brings:
their one bright stroke is `aqua`, the colour of its banner on the website,
rather than Massif's orange.

## Drawing them again

```bash
node docs/assets/src/build.mjs
```

The geometry comes from the Hairline kernel (`kernel.js` of the
`hairline-create` skill, read from `~/.claude/skills/hairline-create/` or from
the file `HAIRLINE_KERNEL` names). `build.mjs` writes into `docs/assets`; give
it another folder, and figure names, to draw only some.

To look at a figure frame by frame, `sheet.mjs` lays both themes side by side,
paused at the times given, and prints where the picture is (it needs
`playwright-core` and Chrome):

```bash
node docs/assets/src/sheet.mjs rivers 0,2,3,5
```
