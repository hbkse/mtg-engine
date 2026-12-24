use crate::ids::WINDGRACE_ACOLYTE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Windgrace Acolyte: Flying
// When this creature enters, mill three cards and you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDGRACE_ACOLYTE,
        "Windgrace Acolyte",
        "{4}{B}",
        &["Cat", "Warrior"],
        3,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
            Effect::gain_life(3),
        ]))
        .with_text("When this creature enters, mill three cards and you gain 3 life."),
    )
}
