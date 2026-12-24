use crate::helpers::*;
use crate::ids::GORILLA_CHIEFTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Gorilla Chieftain: {1}{G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GORILLA_CHIEFTAIN,
        "Gorilla Chieftain",
        "{2}{G}{G}",
        &["Ape"],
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
