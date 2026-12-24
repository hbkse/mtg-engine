use crate::helpers::*;
use crate::ids::SLIPTIDE_SERPENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Sliptide Serpent: {3}{U}: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIPTIDE_SERPENT,
        "Sliptide Serpent",
        "{4}{U}{U}",
        &["Serpent"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("{3}{U}: Return this creature to its owner's hand."),
    )
}
