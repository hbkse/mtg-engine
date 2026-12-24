use crate::helpers::*;
use crate::ids::BROOD_OF_COCKROACHES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Brood of Cockroaches: When this creature is put into your graveyard from the battlefield, at the beginning of the next end step, you lose 1 life and return this card to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BROOD_OF_COCKROACHES,
        "Brood of Cockroaches",
        "{1}{B}",
        &["Insect"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::attached_self().you_own(),
                FilterZone::Battlefield,
            ),
            vec![],
            at_next_end_step(Effect::seq(vec![
                lose(1, PlayerRef::Controller),
                Effect::ReturnToHand(Objects::This),
            ])),
        )
        .with_text("When this creature is put into your graveyard from the battlefield, at the beginning of the next end step, you lose 1 life and return this card to your hand."),
    )
}
