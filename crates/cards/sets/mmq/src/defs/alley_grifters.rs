use crate::helpers::*;
use crate::ids::ALLEY_GRIFTERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Alley Grifters: Whenever this creature becomes blocked, defending player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALLEY_GRIFTERS,
        "Alley Grifters",
        "{1}{B}{B}",
        &["Human", "Mercenary"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                by: None,
            },
            vec![],
            discard_for(1, PlayerRef::DefendingPlayer),
        )
        .with_text("Whenever this creature becomes blocked, defending player discards a card."),
    )
}
