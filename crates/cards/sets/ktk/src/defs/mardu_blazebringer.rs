use crate::ids::MARDU_BLAZEBRINGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Mardu Blazebringer: When this creature attacks or blocks, sacrifice it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_BLAZEBRINGER,
        "Mardu Blazebringer",
        "{2}{R}",
        &["Ogre", "Warrior"],
        4,
        4,
    )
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
            // Rule 511.2: a delayed trigger as the end of combat step begins.
            Effect::Delayed {
                at: DelayedAt::EndOfCombat,
                effect: Box::new(Effect::sacrifice(Objects::Matching(
                    ObjectFilter::attached_self(),
                ))),
                targets: vec![],
                this_turn: false,
            },
        )
        .with_text("When this creature attacks or blocks, sacrifice it at end of combat."),
    )
}
