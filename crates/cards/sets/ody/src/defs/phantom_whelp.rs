use crate::ids::PHANTOM_WHELP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Phantom Whelp: When this creature attacks or blocks, return it to its owner's hand at end of combat. (Return it only if it's on the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_WHELP,
        "Phantom Whelp",
        "{1}{U}",
        &["Illusion", "Dog"],
        2,
        2,
    )
    // Rule 511.2: a delayed trigger as the end of combat step begins; it finds
    // the creature only if it's still there.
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
            Effect::delayed(
                DelayedAt::EndOfCombat,
                Effect::ReturnToHand(Objects::Matching(ObjectFilter::attached_self())),
            ),
        )
        .with_text(
            "When this creature attacks or blocks, return it to its owner's hand at end of combat.",
        ),
    )
}
