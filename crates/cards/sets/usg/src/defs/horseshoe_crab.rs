use crate::helpers::*;
use crate::ids::HORSESHOE_CRAB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Horseshoe Crab: {U}: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORSESHOE_CRAB, "Horseshoe Crab", "{2}{U}", &["Crab"], 1, 3)
        .with_ability(
            Ability::activated(vec![mana("{U}")], vec![], Effect::Untap(Objects::This))
                .with_text("{U}: Untap this creature."),
        )
}
