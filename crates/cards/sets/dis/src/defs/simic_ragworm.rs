use crate::helpers::*;
use crate::ids::SIMIC_RAGWORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Simic Ragworm: {U}: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIMIC_RAGWORM, "Simic Ragworm", "{3}{G}", &["Worm"], 3, 3)
        .with_ability(
            Ability::activated(vec![mana("{U}")], vec![], Effect::Untap(Objects::This))
                .with_text("{U}: Untap this creature."),
        )
}
