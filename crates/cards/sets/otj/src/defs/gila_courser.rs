use crate::helpers::*;
use crate::ids::GILA_COURSER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;
use mtg_engine_core::target::ObjectFilter;

// Gila Courser: Whenever this creature attacks while saddled, exile the top card of your library. Until the end of your next turn, you may play that card.
// Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GILA_COURSER,
        "Gila Courser",
        "{2}{R}",
        &["Lizard", "Mount"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            may_play_top(1, None, PlayUntil::EndOfYourNextTurn),
        )
        .with_text("Whenever this creature attacks while saddled, exile the top card of your library. Until the end of your next turn, you may play that card."),
    )
    .with_ability(Ability::saddle(1))
}
