use crate::ids::WALL_OF_JUNK;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Wall of Junk: Defender (This creature can't attack.) When this creature blocks, return it to its owner's hand at end of combat. (Return it only if it's on the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_JUNK, "Wall of Junk", "{2}", &["Wall"], 0, 7)
        .also_type(CardType::Artifact)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: false,
                    blocked: None,
                },
                vec![],
                // Rule 511.2: "at end of combat" is a delayed trigger
                // that triggers as the end of combat step begins; it
                // finds the Wall only if it's still on the battlefield.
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
                "When this creature blocks, return it to its owner's hand at end of combat.",
            ),
        )
}
