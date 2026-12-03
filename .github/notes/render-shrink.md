**Render no longer stops after the map changes**

Going back to the Render side after changing the map, on the Terrain side for example, could stop Massif: the renderer, packing the map's blocks shorter than before, sent them to the graphics card over the range it had marked for the longer ones. It now sends the shorter scene whole.
