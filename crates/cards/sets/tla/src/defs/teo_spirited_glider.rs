use crate::helpers::*;
use crate::ids::TEO_SPIRITED_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Teo, Spirited Glider: Flying
// Whenever one or more creatures you control with flying attack, draw a card, then discard a card. When you discard a nonland card this way, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEO_SPIRITED_GLIDER,
        "Teo, Spirited Glider",
        "{3}{U}",
        &["Human", "Pilot", "Ally"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once however many of them attack.
            Trigger::OneOrMore(
                EventFilter::attacked(Who::You)
                    .object(creatures_you_control().with_keyword(Flying)),
            ),
            vec![],
            Effect::seq(vec![
                loot().named("discarded"),
                // Rule 603.12: a reflexive trigger, only if the discarded
                // card (the last moved) is a nonland card.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(
                            // Wherever the discarded card went (exile, by
                            // madness, 702.35a).
                            ObjectFilter::in_zone(FilterZone::Any)
                                .among(Objects::named("discarded"))
                                .not_type(Land),
                        ),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature().you_control()],
                        effect: Box::new(plus_one_counter(Objects::Target(0))),
                    },
                ),
            ]),
        )
        .with_text("Whenever one or more creatures you control with flying attack, draw a card, then discard a card. When you discard a nonland card this way, put a +1/+1 counter on target creature you control."),
    )
}
