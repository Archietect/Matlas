**Workshop palettes in the Node Library, and a clearer error on composites**

A node-graph package's SatMap palettes now show in the Node Library under their pack, as SatMap → Volcanic Night and so on: picking one adds a plain SatMap set to that palette (its colours, its blocks, and the Shift and rock slopes it is made for), as one step to undo, rather than a composite. A composite left without one of its required inputs, such as its Height, now says "needs its input Height" on its own node, instead of naming a node inside it that could not be evaluated.
