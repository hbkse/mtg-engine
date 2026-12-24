use crate::helpers::*;
use crate::ids::SANDBENDER_SCAVENGERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sandbender Scavengers: Whenever you sacrifice another permanent, put a +1/+1 counter on this creature.
// When this creature dies, you may exile it. When you do, return target creature card with mana value less than or equal to this creature's power from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDBENDER_SCAVENGERS,
        "Sandbender Scavengers",
        "{W}{B}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().other()),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever you sacrifice another permanent, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    // Rule 603.12: "when you do", only if it was exiled;
                    // its power is its last known power (608.2h).
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: Amount::named("exiled"),
                            n: 1,
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(
                                creature_card_in_your_graveyard().max_mana_value_amount(
                                    Amount::Quantity {
                                        of: Objects::This,
                                        what: Quantity::Power,
                                    },
                                ),
                            )],
                            effect: Box::new(Effect::PutOntoBattlefield {
                                what: Objects::Target(0),
                                owner_controls: false,
                                tapped: false,
                                counters: vec![],
                                under: None,
                                attached_to: None,
                            }),
                        },
                    ),
                ])),
            },
        )
        .with_text("When this creature dies, you may exile it. When you do, return target creature card with mana value less than or equal to this creature's power from your graveyard to the battlefield."),
    )
}
