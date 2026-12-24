use crate::helpers::*;
use crate::ids::KATARA_HEROIC_HEALER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Katara, Heroic Healer: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
// When Katara enters, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KATARA_HEROIC_HEALER,
        "Katara, Heroic Healer",
        "{4}{W}",
        &["Human", "Warrior", "Ally"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::when_enters(plus_one_counter_on(Objects::Matching(
            creatures_you_control().other(),
        )))
        .with_text("When Katara enters, put a +1/+1 counter on each other creature you control."),
    )
}
