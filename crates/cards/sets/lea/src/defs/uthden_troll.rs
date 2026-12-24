use crate::helpers::*;
use crate::ids::UTHDEN_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Uthden Troll: {R}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UTHDEN_TROLL, "Uthden Troll", "{2}{R}", &["Troll"], 2, 2).with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{R}: Regenerate this creature."),
    )
}
