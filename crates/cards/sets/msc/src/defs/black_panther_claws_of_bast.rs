use crate::helpers::*;
use crate::ids::BLACK_PANTHER_CLAWS_OF_BAST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Black Panther, Claws of Bast: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// Whenever a creature you control attacks alone, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_PANTHER_CLAWS_OF_BAST,
        "Black Panther, Claws of Bast",
        "{2}{W}",
        &["Human", "Warrior", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(creatures_you_control()),
            vec![],
            plus_one_counter(Objects::Triggering),
        )
        .with_text("Whenever a creature you control attacks alone, put a +1/+1 counter on it."),
    )
}
