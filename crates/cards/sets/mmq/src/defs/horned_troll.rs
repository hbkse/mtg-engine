use crate::helpers::*;
use crate::ids::HORNED_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Horned Troll: {G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HORNED_TROLL, "Horned Troll", "{2}{G}", &["Troll"], 2, 2).with_ability(
        Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{G}: Regenerate this creature."),
    )
}
