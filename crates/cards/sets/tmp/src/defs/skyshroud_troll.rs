use crate::helpers::*;
use crate::ids::SKYSHROUD_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Skyshroud Troll: {1}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYSHROUD_TROLL,
        "Skyshroud Troll",
        "{2}{G}{G}",
        &["Troll", "Giant"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{1}{G}: Regenerate this creature."),
    )
}
