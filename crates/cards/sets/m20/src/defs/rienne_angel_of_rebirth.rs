use crate::helpers::*;
use crate::ids::RIENNE_ANGEL_OF_REBIRTH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Rienne, Angel of Rebirth: Flying
// Other multicolored creatures you control get +1/+0.
// Whenever another multicolored creature you control dies, return it to its owner's hand at the beginning of the next end step.
pub fn card() -> CardDefinition {
    let other_multicolored = || {
        ObjectFilter::creature()
            .you_control()
            .multicolored()
            .other()
    };
    CardDefinition::creature(
        RIENNE_ANGEL_OF_REBIRTH,
        "Rienne, Angel of Rebirth",
        "{2}{R}{G}{W}",
        &["Angel"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(other_multicolored(), 1, 0))
    .with_ability(
        // Rule 603.7: a delayed trigger about the card it became (603.7c).
        Ability::triggered(
            Trigger::dies(other_multicolored()),
            vec![],
            at_next_end_step(Effect::ReturnToHand(Objects::Triggering)),
        )
        .with_text("Whenever another multicolored creature you control dies, return it to its owner's hand at the beginning of the next end step."),
    )
}
