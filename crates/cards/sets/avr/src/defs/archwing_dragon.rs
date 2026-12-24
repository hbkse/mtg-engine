use crate::ids::ARCHWING_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Archwing Dragon: Flying, haste
// At the beginning of the end step, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHWING_DRAGON,
        "Archwing Dragon",
        "{2}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("At the beginning of the end step, return this creature to its owner's hand."),
    )
}
