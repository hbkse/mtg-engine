use crate::ids::SPINED_MEGALODON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Spined Megalodon: Hexproof (This creature can't be the target of spells or abilities your opponents control.)
// Whenever this creature attacks, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINED_MEGALODON,
        "Spined Megalodon",
        "{5}{U}{U}",
        &["Shark"],
        5,
        7,
    )
    .with_keywords(&[Keyword::Hexproof])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self()),
            vec![],
            Effect::scry(1),
        )
        .with_text("Whenever this creature attacks, scry 1."),
    )
}
