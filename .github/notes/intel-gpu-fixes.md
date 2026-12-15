**Massif starts on Intel graphics whose Vulkan driver crashes**

On Windows, when a graphics card's driver crashes as Massif starts (as Intel's Vulkan driver did on some laptops, before the window even appeared), Massif now says so and sets that graphics API aside on this computer: the message reads "Massif will start with DirectX 12 next time", and the next start draws with it without having to set WGPU_BACKEND. The 3D view, the terrain view and the tree preview also clear their images as they make them, so that no image is shown before its first frame is drawn.
