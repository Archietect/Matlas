**The map no longer freezes when it opens with streams**

Opening a map, or switching dimension, while the 2D or 3D view was drawing could freeze Massif for good on a map with streams: reading which tiles hold a stream and drawing the tiles near them waited on each other. They no longer do.
