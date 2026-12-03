--!strict
-- Water Levels: exports the water's height to an eighth of a block for the
-- Water Levels mod by Argent (Arda), for Conquest Reforged and ArdaCraft maps.
--
-- Massif keeps the water of streams and smooth water to an eighth of a
-- block. The game's water stands in whole blocks: this extension asks the
-- export to write the block the surface lies in as water (the surface
-- rounded up), then tells the mod how much of that block is water.
--
-- The mod reads a compound at the root of each chunk:
--
--   "waterlevels:levels": {
--     y:      IntArray,  the Y of each horizontal layer listed, rising;
--     levels: ByteArray, 128 bytes per layer in the same order: the level of
--             each column of the layer, z * 16 + x, two to a byte (the even
--             column in the low four bits, the odd one in the high four).
--   }
--
-- A level is the water in eighths of the block, 1 to 7 (8: a full block);
-- 0 leaves the block as the game has it. It is written only on blocks that
-- hold still water: water, or a block with waterlogged=true. The mod adds
-- no block: without it the world loads with the game's own water.
--
-- The mod is not published yet: the packing above is read from its
-- author's description and may change. It is set here, in one place.

local NAME = "waterlevels:levels"
local BYTES_PER_LAYER = 128

massif.on_export_chunk(function(chunk)
	local columns = chunk:partial_water()
	if #columns == 0 then
		return
	end
	local layers: { [number]: { number } } = {}
	local ys: { number } = {}
	for _, c in columns do
		local y = c.top
		if chunk:still_water(c.x, y, c.z) then
			local layer = layers[y]
			if layer == nil then
				layer = table.create(BYTES_PER_LAYER, 0)
				layers[y] = layer
				table.insert(ys, y)
			end
			local i = c.z * 16 + c.x
			local b = i // 2 + 1
			if i % 2 == 0 then
				layer[b] = bit32.bor(bit32.band(layer[b], 0xF0), c.eighths)
			else
				layer[b] = bit32.bor(bit32.band(layer[b], 0x0F), bit32.lshift(c.eighths, 4))
			end
		end
	end
	if #ys == 0 then
		return
	end
	table.sort(ys)
	local bytes: { number } = {}
	for _, y in ys do
		table.move(layers[y], 1, BYTES_PER_LAYER, #bytes + 1, bytes)
	end
	chunk:put(NAME, nbt.compound({ y = nbt.int_array(ys), levels = nbt.byte_array(bytes) }))
end, { round_water_up = true })
