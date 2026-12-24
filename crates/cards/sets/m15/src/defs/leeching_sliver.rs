use crate::helpers::*;
use crate::ids::LEECHING_SLIVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Leeching Sliver: Whenever a Sliver you control attacks, defending player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEECHING_SLIVER,
        "Leeching Sliver",
        "{1}{B}",
        &["Sliver"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::creature().subtype("Sliver").you_control()),
            vec![],
            lose(1, PlayerRef::DefendingPlayer),
        )
        .with_text("Whenever a Sliver you control attacks, defending player loses 1 life."),
    )
}
