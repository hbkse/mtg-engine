use crate::helpers::*;
use crate::ids::JOUSTING_DUMMY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Jousting Dummy: {3}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOUSTING_DUMMY,
        "Jousting Dummy",
        "{2}",
        &["Scarecrow", "Knight"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(vec![mana("{3}")], vec![], Effect::pump_self(1, 0))
            .with_text("{3}: This creature gets +1/+0 until end of turn."),
    )
}
