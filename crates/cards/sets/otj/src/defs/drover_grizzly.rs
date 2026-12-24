use crate::ids::DROVER_GRIZZLY;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Drover Grizzly: Whenever this creature attacks while saddled, creatures you control gain trample until end of turn.
// Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROVER_GRIZZLY,
        "Drover Grizzly",
        "{2}{G}",
        &["Bear", "Mount"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(ObjectFilter::creature().you_control()),
                Trample,
            ),
        )
        .with_text("Whenever this creature attacks while saddled, creatures you control gain trample until end of turn."),
    )
    .with_ability(Ability::saddle(1))
}
