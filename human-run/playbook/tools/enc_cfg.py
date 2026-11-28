# Section configuration of enc_gen.py (exec'd there): the maps each section's stages walk, its hunts,
# its statics. Maps are where the controller can meet wild Pokemon (grass, caves; Safari areas), taken
# from the stage list (`play/legs*.rs`, `early2.rs`).

MASTER = [
    {
        "species": "SPECIES_MEWTWO",
        "act": {"catch": {"ball": "ITEM_MASTER_BALL", "max_balls": 1}},
        "note": "static, Lv70 (decompiled/data/maps/CeruleanCave_B1F/scripts.inc:37): the Master Ball from the Silph president, thrown on the first menu",
    }
]
SNORLAX = [
    {
        "species": "SPECIES_SNORLAX",
        "act": "run",
        "note": "static Lv30 (Route 12 / 16, woken with the Poke Flute; catch rate 25, asleep after the flute is not a state the battle starts in): run; no catch, the Master Ball is Mewtwo's",
    }
]

sec("bill", ["MAP_ROUTE24", "MAP_ROUTE25"])
sec("rocktunnel", ["MAP_ROUTE5", "MAP_ROUTE6", "MAP_ROUTE9", "MAP_ROUTE10", "MAP_ROCK_TUNNEL_1F", "MAP_ROCK_TUNNEL_B1F"])
sec("hideout", ["MAP_ROUTE7", "MAP_ROUTE8"])
sec(
    "tower",
    ["MAP_POKEMON_TOWER_3F", "MAP_POKEMON_TOWER_4F", "MAP_POKEMON_TOWER_5F", "MAP_POKEMON_TOWER_6F", "MAP_ROUTE16"],
    statics=[SNORLAX],
)
sec(
    "koga",
    [
        "MAP_ROUTE16",
        "MAP_ROUTE17",
        "MAP_ROUTE18",
        "MAP_SAFARI_ZONE_CENTER",
        "MAP_SAFARI_ZONE_EAST",
        "MAP_SAFARI_ZONE_NORTH",
        "MAP_SAFARI_ZONE_WEST",
    ],
)
sec(
    "blaine",
    [
        "MAP_POWER_PLANT",
        "MAP_ROUTE21_NORTH",
        "MAP_ROUTE21_SOUTH",
        "MAP_POKEMON_MANSION_1F",
        "MAP_POKEMON_MANSION_2F",
        "MAP_POKEMON_MANSION_3F",
        "MAP_POKEMON_MANSION_B1F",
    ],
)
sec("sevii1", ["MAP_TWO_ISLAND_CAPE_BRINK", "MAP_THREE_ISLAND_BOND_BRIDGE", "MAP_THREE_ISLAND_BERRY_FOREST"])
sec("silph", [])
sec("giovanni3", ["MAP_DIGLETTS_CAVE_B1F"])
sec("victory", ["MAP_ROUTE22", "MAP_ROUTE23", "MAP_VICTORY_ROAD_1F", "MAP_VICTORY_ROAD_2F", "MAP_VICTORY_ROAD_3F"])
sec("league1", [])
sec(
    "postgame",
    [
        "MAP_ONE_ISLAND_KINDLE_ROAD",
        "MAP_MT_EMBER_EXTERIOR",
        "MAP_FOUR_ISLAND_ICEFALL_CAVE_1F",
        "MAP_FOUR_ISLAND_ICEFALL_CAVE_B1F",
        "MAP_FIVE_ISLAND_MEADOW",
    ],
    full_run=False,
)
sec(
    "mewtwo",
    ["MAP_CERULEAN_CAVE_1F", "MAP_CERULEAN_CAVE_2F", "MAP_CERULEAN_CAVE_B1F"],
    statics=[MASTER],
    # ext-M: no catches in Cerulean Cave. The dex is 60+ by then (Oak's check, PalletTown/scripts.inc:50-57),
    # and a sixth party mon sends Mewtwo to the PC (ext-M-m3-ext-A-smoke2-s83: Ditto caught with the fill's
    # leftover Poke Balls, then "Mewtwo not in the party after the battle"; the lead fainted throwing at Lv58-67).
    catch=False,
    notes=["Cerulean Cave: run from every wild mon; only Mewtwo is caught (Master Ball)."],
)
sec("league2", [])


# Hunts: Main97 fills the dex on the way ("Start E4R1 (60,60)", main97-route.md section 9); the controller
# walks most routes with Repel off but meets almost nothing on the bike, so the top-up is explicit. Each
# hunt stops after one new species, so a site with k wanted species gets up to k entries. They need
# balls: the Great Balls come with the Celadon shopping (the `xbuy` stage), so no hunt before it.
GB = {"have_ge": {"item": "ITEM_GREAT_BALL", "n": 2}}


def hunts(after, site, species, n, max_s=45):
    return [
        dict(after=after, site=site, species=species, max_s=max_s, when=GB,
             note=f"top-up for the 60 (Main97 catches these on the way): up to {n} new of {len(species)}")
        for _ in range(n)
    ]


SEC["koga"]["hunts"] += hunts("cycling-road", "MAP_ROUTE18", ["SPECIES_RATICATE", "SPECIES_DODUO", "SPECIES_RATTATA"], 1)
SEC["giovanni3"]["hunts"] += hunts("giovanni", "MAP_VIRIDIAN_FOREST", ["SPECIES_CATERPIE", "SPECIES_WEEDLE"], 2)
