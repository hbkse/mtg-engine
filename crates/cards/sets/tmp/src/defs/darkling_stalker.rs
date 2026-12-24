use crate::helpers::*;
use crate::ids::DARKLING_STALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Darkling Stalker: {B}: Regenerate this creature.
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKLING_STALKER,
        "Darkling Stalker",
        "{3}{B}",
        &["Shade", "Spirit"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, 1))
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
    )
}
