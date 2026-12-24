use crate::helpers::*;
use crate::ids::JAILBREAK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, FilterZone, TargetSpec};

// Jailbreak: Return target permanent card in an opponent's graveyard to the battlefield under their control. When that permanent enters, return up to one target permanent card with equal or lesser mana value from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JAILBREAK, "Jailbreak", "{1}{W}").spell(
        vec![TargetSpec::object(
            permanent_card(FilterZone::Graveyard).controlled_by(ControllerFilter::Opponent),
        )],
        Effect::seq(vec![
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            }
            .named("returned"),
            // Only if it entered; the second target is chosen then (603.12).
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("returned"),
                    n: 1,
                },
                Effect::ReflexiveTrigger {
                    targets: vec![
                        TargetSpec::object(
                            permanent_card(FilterZone::Graveyard)
                                .you_control()
                                .max_mana_value_amount(Amount::Quantity {
                                    of: Objects::named("returned"),
                                    what: Quantity::ManaValue,
                                }),
                        )
                        .optional(),
                    ],
                    effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
                },
            ),
        ]),
    )
}
