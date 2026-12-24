use crate::helpers::*;
use crate::ids::MARANG_RIVER_SKELETON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Marang River Skeleton: {B}: Regenerate this creature.
// Megamorph {3}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARANG_RIVER_SKELETON,
        "Marang River Skeleton",
        "{1}{B}",
        &["Skeleton"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
    .with_ability(Ability::megamorph("{3}{B}"))
}
