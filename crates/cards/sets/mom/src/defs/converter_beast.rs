use crate::ids::CONVERTER_BEAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Converter Beast: When this creature enters, incubate 5. (Create an Incubator token with five +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONVERTER_BEAST,
        "Converter Beast",
        "{3}{G}",
        &["Phyrexian", "Beast"],
        0,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::incubate(Amount::Fixed(5)))
            .with_text("When this creature enters, incubate 5."),
    )
}
