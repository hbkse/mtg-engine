use crate::ids::SELENIA_DARK_ANGEL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Selenia, Dark Angel: Flying
// Pay 2 life: Return Selenia to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SELENIA_DARK_ANGEL,
        "Selenia, Dark Angel",
        "{3}{W}{B}",
        &["Phyrexian", "Angel"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::PayLife(2)],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Pay 2 life: Return Selenia to its owner's hand."),
    )
}
