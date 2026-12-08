**Apply to map no longer takes all night above 4K**

Applying a node graph to a map larger than 4,096 blocks no longer computes the same eroded regions over and over: Apply now keeps as many of them in memory as the computer allows, half its RAM, and gives that memory back when it ends. A Caldera graph applied at 8,192 blocks now takes about 8 minutes where it stopped at a third after more than half an hour, and at 9,088 blocks about 7 minutes where it took hours.
