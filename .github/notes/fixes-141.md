**Older Intel cards on Windows draw with OpenGL, not the software renderer**
When Direct3D 12 and Vulkan only find Windows' software renderer (Microsoft Basic Render Driver), as on an Intel HD 4600, Massif now tries the card's OpenGL driver first, instead of drawing at a couple of frames a second. Cards with a Direct3D 12 driver, AMD's among them, are not affected.
