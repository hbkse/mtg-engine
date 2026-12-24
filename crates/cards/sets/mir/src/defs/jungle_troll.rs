use crate::helpers::*;
use crate::ids::JUNGLE_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Jungle Troll: {R}: Regenerate this creature.
// {G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JUNGLE_TROLL, "Jungle Troll", "{1}{R}{G}", &["Troll"], 2, 1)
        .with_ability(
            Ability::activated(vec![mana("{R}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{R}: Regenerate this creature."),
        )
        .with_ability(
            Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{G}: Regenerate this creature."),
        )
}
