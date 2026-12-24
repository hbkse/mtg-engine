use crate::helpers::*;
use crate::ids::WRETCHED_DOLL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Wretched Doll: {B}, {T}: Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WRETCHED_DOLL, "Wretched Doll", "{1}{B}", &["Toy"], 3, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(vec![mana("{B}"), Cost::Tap], vec![], Effect::surveil(1))
                .with_text("{B}, {T}: Surveil 1."),
        )
}
