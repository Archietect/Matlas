**Numbered settings in MassifScript work as the reference writes them**

A Forest's `species.1: "spruce"`, `share.2: 0.5` and the other numbered settings can be written bare, as the MassifScript reference lists them. The script stopped with "expected “,” or “)” between the arguments, found the number 0.1", and only the backticked form, `` `species.1`: ``, worked; both now give the same graph.
