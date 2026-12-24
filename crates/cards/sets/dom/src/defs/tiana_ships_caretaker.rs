use crate::helpers::*;
use crate::ids::TIANA_SHIPS_CARETAKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tiana, Ship's Caretaker: Flying, first strike
// Whenever an Aura or Equipment you control is put into a graveyard from the battlefield, you may return that card to its owner's hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIANA_SHIPS_CARETAKER,
        "Tiana, Ship's Caretaker",
        "{3}{R}{W}",
        &["Angel", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent()
                    .you_control()
                    .subtype("Aura")
                    .subtype("Equipment"),
                FilterZone::Battlefield,
            ),
            vec![],
            at_next_end_step(Effect::Optional {
                effect: Box::new(Effect::ReturnToHand(Objects::Triggering)),
            }),
        )
        .with_text("Whenever an Aura or Equipment you control is put into a graveyard from the battlefield, you may return that card to its owner's hand at the beginning of the next end step."),
    )
}
