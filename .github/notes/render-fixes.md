**A still shows as it is drawn**

Rendering a still (Render ▸ Still) no longer leaves the viewport black until it is done when the view's own denoised image was showing: the image fills in sample by sample, and the status tells how long is left once a few percent are drawn. Large stills, 4K at many samples a pixel, no longer queue work on the graphics card faster than it draws, so the interface stays responsive while they render.
