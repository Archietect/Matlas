//! Massif's Japanese village pack: a village of cherry trees grown round a
//! temple's forecourt, the sandō its main road; the hondō facing the
//! forecourt, a pagoda beside it, a bell tower, a torii and a gate near the
//! temple, minka and machiya along the lanes, a tea house, a chōzuya, a
//! well, yatai on the forecourt, stone lanterns along the roads and a
//! hokora by the temple. The buildings are the user's, as they made them.

use std::path::{Path, PathBuf};

/// The pack's schematics, by type folder.
const FILES: &[(&str, &[u8])] = &[
    ("bell_tower/04_shoro.schem", include_bytes!("../../assets/japanese/bell_tower/04_shoro.schem")),
    ("chozuya/chozuya.schem", include_bytes!("../../assets/japanese/chozuya/chozuya.schem")),
    ("house/minka_11x13_aisee.schem", include_bytes!("../../assets/japanese/house/minka_11x13_aisee.schem")),
    ("house/minka_11x13_marchande.schem", include_bytes!("../../assets/japanese/house/minka_11x13_marchande.schem")),
    ("house/minka_11x13_simple.schem", include_bytes!("../../assets/japanese/house/minka_11x13_simple.schem")),
    ("house/minka_7x9_aisee.schem", include_bytes!("../../assets/japanese/house/minka_7x9_aisee.schem")),
    ("house/minka_7x9_marchande.schem", include_bytes!("../../assets/japanese/house/minka_7x9_marchande.schem")),
    ("house/minka_7x9_simple.schem", include_bytes!("../../assets/japanese/house/minka_7x9_simple.schem")),
    ("house/minka_9x11_aisee.schem", include_bytes!("../../assets/japanese/house/minka_9x11_aisee.schem")),
    ("house/minka_9x11_marchande.schem", include_bytes!("../../assets/japanese/house/minka_9x11_marchande.schem")),
    ("house/minka_9x11_simple.schem", include_bytes!("../../assets/japanese/house/minka_9x11_simple.schem")),
    ("machiya/machiya_potier.schem", include_bytes!("../../assets/japanese/machiya/machiya_potier.schem")),
    ("machiya/machiya_tisserand.schem", include_bytes!("../../assets/japanese/machiya/machiya_tisserand.schem")),
    ("market/09_yatai_rouge.schem", include_bytes!("../../assets/japanese/market/09_yatai_rouge.schem")),
    ("market/10_yatai_blanc.schem", include_bytes!("../../assets/japanese/market/10_yatai_blanc.schem")),
    ("pagoda/02_pagode.schem", include_bytes!("../../assets/japanese/pagoda/02_pagode.schem")),
    ("props/hokora.schem", include_bytes!("../../assets/japanese/props/hokora.schem")),
    ("props/toro_1.schem", include_bytes!("../../assets/japanese/props/toro_1.schem")),
    ("props/toro_2.schem", include_bytes!("../../assets/japanese/props/toro_2.schem")),
    ("sanmon/sanmon.schem", include_bytes!("../../assets/japanese/sanmon/sanmon.schem")),
    ("tea_house/maison_de_the.schem", include_bytes!("../../assets/japanese/tea_house/maison_de_the.schem")),
    ("temple/01_hondo.schem", include_bytes!("../../assets/japanese/temple/01_hondo.schem")),
    ("torii/03_torii.schem", include_bytes!("../../assets/japanese/torii/03_torii.schem")),
    ("well/puits_japonais.schem", include_bytes!("../../assets/japanese/well/puits_japonais.schem")),
];

/// The pack's manifest.
const MANIFEST: &str = r##"{
  "name": "Japanese",
  "author": "Massif",
  "description": "A Japanese village of cherry trees grown round a temple's forecourt: the hondō facing it, a pagoda beside it, a bell tower, a torii and a gate on the approach, minka and machiya along the lanes, a tea house, stalls on the forecourt.",
  "foundation": 3,
  "sizes": {
    "small": [
      1,
      9
    ],
    "medium": [
      10,
      13
    ],
    "large": [
      14,
      24
    ]
  },
  "types": {
    "temple": {
      "files": {
        "01_hondo.schem": {
          "door": [
            10,
            3,
            16
          ]
        }
      },
      "entrance": "south",
      "share": 0,
      "max": 1,
      "count": 1,
      "unique": true
    },
    "pagoda": {
      "files": {
        "02_pagode.schem": {
          "door": [
            4,
            3,
            8
          ]
        }
      },
      "entrance": "south",
      "share": 0,
      "max": 1,
      "count": 1
    },
    "torii": {
      "files": {
        "03_torii.schem": {
          "door": [
            4,
            3,
            2
          ]
        }
      },
      "entrance": "south",
      "share": 0,
      "max": 1,
      "rules": [
        {
          "count": 1,
          "min_village_size": 12
        }
      ],
      "near": "temple"
    },
    "bell_tower": {
      "files": {
        "04_shoro.schem": {
          "door": [
            3,
            3,
            6
          ]
        }
      },
      "entrance": "south",
      "share": 0,
      "max": 1,
      "count": 1,
      "near": "temple"
    },
    "market": {
      "files": {
        "09_yatai_rouge.schem": {
          "door": [
            2,
            3,
            2
          ]
        },
        "10_yatai_blanc.schem": {
          "door": [
            2,
            3,
            2
          ]
        }
      },
      "entrance": "south",
      "share": 0,
      "max": 4
    },
    "house": {
      "files": {
        "minka_7x9_simple.schem": {
          "door": [
            3,
            3,
            8
          ]
        },
        "minka_7x9_marchande.schem": {
          "door": [
            3,
            3,
            8
          ]
        },
        "minka_7x9_aisee.schem": {
          "door": [
            3,
            3,
            8
          ]
        },
        "minka_9x11_simple.schem": {
          "door": [
            4,
            3,
            10
          ]
        },
        "minka_9x11_marchande.schem": {
          "door": [
            4,
            3,
            10
          ]
        },
        "minka_9x11_aisee.schem": {
          "door": [
            4,
            3,
            10
          ]
        },
        "minka_11x13_simple.schem": {
          "door": [
            5,
            3,
            12
          ]
        },
        "minka_11x13_marchande.schem": {
          "door": [
            5,
            3,
            12
          ]
        },
        "minka_11x13_aisee.schem": {
          "door": [
            5,
            3,
            12
          ]
        }
      },
      "entrance": "south",
      "share": 0.72
    },
    "machiya": {
      "files": {
        "machiya_potier.schem": {
          "door": [
            3,
            3,
            12
          ]
        },
        "machiya_tisserand.schem": {
          "door": [
            3,
            3,
            12
          ]
        }
      },
      "entrance": "south",
      "share": 0.19
    },
    "sanmon": {
      "files": {
        "sanmon.schem": {
          "door": [
            6,
            3,
            6
          ]
        }
      },
      "entrance": "south",
      "share": 0,
      "max": 1,
      "rules": [
        {
          "count": 1,
          "min_village_size": 20
        }
      ],
      "near": "temple"
    },
    "chozuya": {
      "files": {
        "chozuya.schem": {
          "door": [
            2,
            3,
            4
          ]
        }
      },
      "entrance": "south",
      "share": 0.04,
      "max": 1,
      "near": "temple"
    },
    "well": {
      "files": {
        "puits_japonais.schem": {
          "door": [
            1,
            3,
            2
          ]
        }
      },
      "entrance": "south",
      "share": 0.035,
      "max": 1,
      "centre": true
    },
    "tea_house": {
      "files": {
        "maison_de_the.schem": {
          "door": [
            3,
            3,
            6
          ]
        }
      },
      "entrance": "south",
      "share": 0.08,
      "max": 1,
      "edge": true
    }
  },
  "props": {
    "along_roads": [
      "toro"
    ],
    "near": {
      "temple": [
        "hokora"
      ]
    }
  },
  "roads": {
    "main": {
      "width": 3,
      "blocks": {
        "minecraft:gravel": 5,
        "minecraft:andesite": 2,
        "minecraft:stone_bricks": 1
      },
      "edges": {
        "minecraft:stone_bricks": 2,
        "minecraft:andesite": 1
      }
    },
    "side": {
      "width": 2,
      "blocks": {
        "minecraft:dirt_path": 5,
        "minecraft:coarse_dirt": 2,
        "minecraft:gravel": 2
      }
    },
    "square": {
      "width": 21,
      "blocks": {
        "minecraft:gravel": 6,
        "minecraft:andesite": 1,
        "minecraft:coarse_dirt": 1
      },
      "edges": {
        "minecraft:stone_bricks": 4,
        "minecraft:andesite": 2
      },
      "reach": 6,
      "fade": 8
    }
  },
  "gardens": true,
  "layout": {
    "version": 1,
    "reach": 80,
    "steps": [
      {
        "id": "square",
        "kind": "point",
        "role": "square",
        "name": "Temple forecourt",
        "need": "required",
        "help": "Where the temple's forecourt lies: the village grows round it.",
        "color": "#c0392b",
        "ideal": {
          "count": [
            1,
            1
          ]
        }
      },
      {
        "id": "main_road",
        "kind": "road",
        "role": "main",
        "name": "Sandō",
        "need": "optional",
        "help": "The approach to the temple, through its torii, which the lanes join.",
        "color": "#b8a27a"
      }
    ],
    "centre": [
      {
        "type": "temple",
        "faces": "square"
      },
      {
        "type": "pagoda",
        "beside": "temple"
      }
    ]
  }
}"##;

/// Write the Japanese pack into `dir` (`dir/Japanese/…`): its folder.
pub fn write_japanese_pack(dir: &Path) -> std::io::Result<PathBuf> {
    let root = dir.join("Japanese");
    std::fs::create_dir_all(&root)?;
    for (path, bytes) in FILES {
        let p = root.join(path);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(p, bytes)?;
    }
    std::fs::write(root.join("village.json"), MANIFEST)?;
    Ok(root)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_japanese_pack_reads_with_its_temple_and_layout() {
        let dir = std::env::temp_dir().join(format!("massif-japanese-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = write_japanese_pack(&dir).unwrap();
        let read = crate::village::pack::read_pack_checked(&root).unwrap();
        assert!(!read.problems.iter().any(|p| p.serious), "{:?}", read.problems);
        let th = &read.themes[0];
        assert_eq!(th.pack, "Japanese");
        assert!(th.kind("church").is_none(), "the hondō is the temple");
        assert_eq!(th.kind("temple").map(|t| t.variants.len()), Some(1));
        assert_eq!(th.kind("house").map(|t| t.variants.len()), Some(9));
        assert_eq!(th.kind("market").map(|t| t.variants.len()), Some(2));
        assert!(!th.prop("toro").is_empty() && !th.prop("hokora").is_empty(), "the lanterns and the shrine as props");
        let layout = th.layout.as_ref().unwrap();
        assert_eq!(layout.centre.len(), 2);
        assert_eq!(layout.steps.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Temple forecourt", "Sandō"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
