use crate::helpers::*;
use crate::ids::RAVENOUS_BALOTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Ravenous Baloth: Sacrifice a Beast: You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_BALOTH,
        "Ravenous Baloth",
        "{2}{G}{G}",
        &["Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(vec![sacrifice_a("Beast")], vec![], Effect::gain_life(4))
            .with_text("Sacrifice a Beast: You gain 4 life."),
    )
}
