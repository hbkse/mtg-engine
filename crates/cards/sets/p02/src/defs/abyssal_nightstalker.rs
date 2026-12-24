use crate::helpers::*;
use crate::ids::ABYSSAL_NIGHTSTALKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Abyssal Nightstalker: Whenever this creature attacks and isn't blocked, defending player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABYSSAL_NIGHTSTALKER,
        "Abyssal Nightstalker",
        "{3}{B}",
        &["Nightstalker"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AttacksAndIsntBlocked(ObjectFilter::attached_self()),
            vec![],
            discard_for(1, PlayerRef::DefendingPlayer),
        )
        .with_text(
            "Whenever this creature attacks and isn't blocked, defending player discards a card.",
        ),
    )
}
