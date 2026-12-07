**Older Intel cards on Windows draw with OpenGL, not the software renderer**
When Direct3D 12 and Vulkan only find Windows' software renderer (Microsoft Basic Render Driver), as on an Intel HD 4600, Massif now tries the card's OpenGL driver first, instead of drawing at a couple of frames a second. Cards with a Direct3D 12 driver, AMD's among them, are not affected.

**Noise blocks keep their columns**
In Paint terrain ▸ Noise, every block's share is as wide as the others' whatever its name, and the bin to take one out always shows, even in a narrow panel.

**Smoothing a riverbank no longer floods it**
Smoothing land next to a river or lake above the sea no longer spreads rectangles of water onto the shore: land that was dry stays dry, and a bank smoothed down stops at the water's level instead of standing under it.
