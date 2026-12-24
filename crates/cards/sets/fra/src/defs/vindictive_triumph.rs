use crate::ids::VINDICTIVE_TRIUMPH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Vindictive Triumph: Exile target creature or planeswalker. If that permanent's mana value was 3 or less, return it to the battlefield tapped under your control. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VINDICTIVE_TRIUMPH, "Vindictive Triumph", "{W}{B}{B}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::exile(Objects::Target(0)).named("exiled"),
            // "That permanent's mana value" as it last existed (608.2h).
            Effect::when(
                Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::in_zone(FilterZone::Any).max_mana_value(3),
                },
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: true,
                        counters: vec![],
                    }
                    .named("entered"),
                    // The returned permanent follows the target (603.7c).
                    Effect::Delayed {
                        at: mtg_engine_core::state::DelayedAt::NextEndStep,
                        effect: Box::new(Effect::exile(Objects::named("entered"))),
                        targets: vec![],
                        this_turn: false,
                    },
                ]),
            ),
        ]),
    )
}
