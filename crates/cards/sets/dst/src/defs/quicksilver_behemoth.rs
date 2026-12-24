use crate::helpers::*;
use crate::ids::QUICKSILVER_BEHEMOTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Quicksilver Behemoth: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// When this creature attacks or blocks, return it to its owner's hand at end of combat. (Return it only if it's on the battlefield.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(QUICKSILVER_BEHEMOTH, "Quicksilver Behemoth", "{6}{U}", &["Beast"], 4, 5)
.with_ability(Ability::Affinity(artifact()))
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
        .with_text("When this creature attacks or blocks, return it to its owner's hand at end of combat. (Return it only if it's on the battlefield.)"),
    )
}
