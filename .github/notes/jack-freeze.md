**No more freezes when zooming out on a large map with the Info panel open**

With the Info panel open in the Terrain or Biome view, each zoom or move of the map could freeze Massif for seconds on a large map (up to 5.7 s on a map of 53,888 × 43,008 blocks imported from WorldPainter), because its Legend read every tile on screen. It now reads at most 16 × 16 tiles spread over the view: the whole of such a map takes a few milliseconds instead of 4.7 s, and the Legend's shares stay close to the full count.
