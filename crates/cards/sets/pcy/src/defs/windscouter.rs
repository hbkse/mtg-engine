use crate::ids::WINDSCOUTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Windscouter: Flying
// When this creature attacks or blocks, return it to its owner's hand at end of combat. (Return it only if it's on the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WINDSCOUTER,
        "Windscouter",
        "{3}{U}",
        &["Human", "Scout"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            // Rule 511.2: a delayed trigger as the end of combat step
            // begins; it finds the creature only if still there.
            Effect::Delayed {
                at: DelayedAt::EndOfCombat,
                effect: Box::new(Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::attached_self(),
                ))),
                targets: vec![],
                this_turn: false,
            },
        )
        .with_text(
            "When this creature attacks or blocks, return it to its owner's hand at end of combat.",
        ),
    )
}
