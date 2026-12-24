use crate::ids::FOG_ELEMENTAL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Fog Elemental: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature attacks or blocks, sacrifice it at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOG_ELEMENTAL,
        "Fog Elemental",
        "{2}{U}",
        &["Elemental"],
        4,
        4,
    )
    .with_keywords(&[Flying])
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
            // begins; it finds the creature only if it's still there.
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
