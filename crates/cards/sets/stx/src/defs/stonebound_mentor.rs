use crate::helpers::*;
use crate::ids::STONEBOUND_MENTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stonebound Mentor: Whenever one or more cards leave your graveyard, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONEBOUND_MENTOR,
        "Stonebound Mentor",
        "{1}{R}{W}",
        &["Spirit", "Advisor"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(cards_leave_your_graveyard(), vec![], Effect::scry(1))
            .with_text("Whenever one or more cards leave your graveyard, scry 1."),
    )
}
