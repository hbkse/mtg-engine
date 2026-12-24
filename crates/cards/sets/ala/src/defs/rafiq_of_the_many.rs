use crate::helpers::*;
use crate::ids::RAFIQ_OF_THE_MANY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rafiq of the Many: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// Whenever a creature you control attacks alone, it gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAFIQ_OF_THE_MANY,
        "Rafiq of the Many",
        "{1}{G}{W}{U}",
        &["Human", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::exalted())
    .with_ability(
        Ability::triggered(
            Trigger::attacks_alone(creatures_you_control()),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::DoubleStrike),
        )
        .with_text("Whenever a creature you control attacks alone, it gains double strike until end of turn."),
    )
}
