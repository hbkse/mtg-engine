use crate::helpers::*;
use crate::ids::WICCAN_YOUNG_AVENGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayUntil;

// Wiccan, Young Avenger: Whenever you cast a noncreature spell, exile the top card of your library. Until your next end step, you may play that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WICCAN_YOUNG_AVENGER,
        "Wiccan, Young Avenger",
        "{3}{R}",
        &["Mutant", "Warlock", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            may_play_top(1, None, PlayUntil::YourNextEndStep),
        )
        .with_text("Whenever you cast a noncreature spell, exile the top card of your library. Until your next end step, you may play that card."),
    )
}
