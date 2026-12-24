use crate::helpers::*;
use crate::ids::DURKWOOD_TRACKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Durkwood Tracker: {1}{G}, {T}: If this creature is on the battlefield, it deals damage equal to its power to target attacking creature. That creature deals damage equal to its power to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DURKWOOD_TRACKER,
        "Durkwood Tracker",
        "{4}{G}",
        &["Giant"],
        4,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{1}{G}")), Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::when(
                Condition::this_on_battlefield(),
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    },
                    Effect::DealDamage {
                        from: Objects::Target(0),
                        to: DamageTo::Each(ObjectFilter::attached_self()),
                        amount: Amount::Quantity {
                            of: Objects::Target(0),
                            what: Quantity::Power,
                        },
                    },
                ]),
            ),
        )
        .with_text("{1}{G}, {T}: If this creature is on the battlefield, it deals damage equal to its power to target attacking creature. That creature deals damage equal to its power to this creature."),
    )
}
