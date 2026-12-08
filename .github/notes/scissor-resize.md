**No more stop when the window changes size, and workspaces can be renamed**

Massif no longer stops on a "Scissor Rect is not contained in the render target" error when its window is resized or moved to another screen while a frame is drawn: that frame is skipped and the next one drawn at the new size. A workspace tab, such as "Generator 2", is renamed by double-clicking it or with Rename in its right-click menu; Return keeps the new name and Escape the old one.
