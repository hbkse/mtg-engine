use crate::ids::TRAINED_ARYNX;
use mtg_engine_core::ability::{Ability, Keyword::FirstStrike, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Trained Arynx: Whenever this creature attacks while saddled, it gains first strike until end of turn. Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAINED_ARYNX,
        "Trained Arynx",
        "{1}{W}",
        &["Cat", "Beast", "Mount"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, FirstStrike),
                Effect::scry(1),
            ]),
        )
        .with_text("Whenever this creature attacks while saddled, it gains first strike until end of turn. Scry 1."),
    )
    .with_ability(Ability::saddle(2))
}
