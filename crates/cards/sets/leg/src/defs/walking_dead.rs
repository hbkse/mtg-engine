use crate::helpers::*;
use crate::ids::WALKING_DEAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Walking Dead: {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALKING_DEAD, "Walking Dead", "{1}{B}", &["Zombie"], 1, 1)
        .with_ability(
            Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{B}: Regenerate this creature."),
        )
}
