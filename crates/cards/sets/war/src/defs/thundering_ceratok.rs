use crate::helpers::*;
use crate::ids::THUNDERING_CERATOK;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Thundering Ceratok: Trample
// When this creature enters, other creatures you control gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDERING_CERATOK,
        "Thundering Ceratok",
        "{4}{G}",
        &["Rhino"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::gain_keyword(
            Objects::Matching(creatures_you_control().other()),
            Keyword::Trample,
        ))
        .with_text("When this creature enters, other creatures you control gain trample until end of turn."),
    )
}
