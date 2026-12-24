use crate::helpers::*;
use crate::ids::TRADEWIND_RIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tradewind Rider: Flying
// {T}, Tap two untapped creatures you control: Return target permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRADEWIND_RIDER,
        "Tradewind Rider",
        "{3}{U}",
        &["Spirit"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::tap_matching(creatures_you_control(), 2)],
            vec![TargetSpec::permanent()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{T}, Tap two untapped creatures you control: Return target permanent to its owner's hand."),
    )
}
