**Erosion at full detail on large maps, and Bake**

On maps larger than the simulation resolution, Erosion, Micro erosion and Rock slide now refine their result where the map is made at full detail, region by region, blended so that no seam shows: a 16k map's valleys, gullies and scree keep their finest detail instead of being enlarged from a coarser run. Right-click a node ▸ Bake to make its result once and keep it in a file beside the map: a Baked node then stands in for it, giving the very same relief on every machine without computing it again.
