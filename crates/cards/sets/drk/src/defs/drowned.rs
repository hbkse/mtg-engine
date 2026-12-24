use crate::helpers::*;
use crate::ids::DROWNED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Drowned: {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DROWNED, "Drowned", "{1}{U}", &["Zombie"], 1, 1).with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}
