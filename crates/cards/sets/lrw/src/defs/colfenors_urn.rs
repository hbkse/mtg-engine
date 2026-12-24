use crate::ids::COLFENORS_URN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Colfenor's Urn: Whenever a creature with toughness 4 or greater is put into your graveyard from the battlefield, you may exile it.
// At the beginning of the end step, if three or more cards have been exiled with this artifact, sacrifice it. If you do, return those cards to the battlefield under their owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COLFENORS_URN, "Colfenor's Urn", "{3}")
        .with_ability(
            Ability::triggered(
                // Judged as it last existed (603.10a).
                Trigger::dies(ObjectFilter::creature().min_toughness(4).you_own()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::ExileWithSource(Objects::Triggering)),
                },
            )
            .with_text("Whenever a creature with toughness 4 or greater is put into your graveyard from the battlefield, you may exile it."),
        )
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::ExiledWithThis,
                        what: Aggregate::Count,
                    },
                    n: 3,
                },
                vec![],
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::when(
                        Condition::YouSacrificedThisWay,
                        Effect::PutOntoBattlefield {
                            what: Objects::ExiledWithThis,
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of the end step, if three or more cards have been exiled with this artifact, sacrifice it. If you do, return those cards to the battlefield under their owner's control."),
        )
}
