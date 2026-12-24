use crate::ids::JEWELED_AMULET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Jeweled Amulet: {1}, {T}: Put a charge counter on this artifact. Note the type of mana spent to pay this activation cost. Activate only if there are no charge counters on this artifact. {T}, Remove a charge counter from this artifact: Add one mana of this artifact's last noted type.
// Rule 607.2e: the second ability refers to the type the first noted.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(JEWELED_AMULET, "Jeweled Amulet", "{0}")
        .with_ability(jeweled_amulet_charge())
        .with_ability(Ability::Activated(
            mtg_engine_core::ability::ActivatedAbility {
                mana_ability: true,
                ..mtg_engine_core::ability::ActivatedAbility::new(
                    vec![
                        mtg_engine_core::ability::Cost::Tap,
                        mtg_engine_core::ability::Cost::RemoveCounters {
                            counter: mtg_engine_core::object::CounterKind::Named("charge".into()),
                            count: 1,
                        },
                    ],
                    vec![],
                    Effect::produce(mtg_engine_core::effect::ManaProduce::NotedType),
                )
            },
        ))
}

/// "{1}, {T}: Put a charge counter on this artifact. Note the type of mana
/// spent to pay this activation cost. Activate only if there are no charge
/// counters on this artifact."
fn jeweled_amulet_charge() -> Ability {
    let charge = mtg_engine_core::object::CounterKind::Named("charge".into());
    let Ability::Activated(a) = Ability::activated(
        vec![
            mtg_engine_core::ability::Cost::Mana(mtg_engine_core::mana::ManaCost::parse("{1}").unwrap()),
            mtg_engine_core::ability::Cost::Tap,
        ],
        vec![],
        Effect::seq(vec![
            Effect::PutCounters {
                on: Objects::This,
                counter: charge.clone(),
                count: 1.into(),
            },
            Effect::NoteManaSpent,
        ]),
    )
    .with_text("{1}, {T}: Put a charge counter on this artifact. Note the type of mana spent to pay this activation cost. Activate only if there are no charge counters on this artifact.") else {
        unreachable!()
    };
    Ability::Activated(mtg_engine_core::ability::ActivatedAbility {
        condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
            amount: mtg_engine_core::effect::Amount::Quantity {
                of: Objects::This,
                what: mtg_engine_core::effect::Quantity::Counters(charge),
            },
            n: 1,
        }))),
        ..a
    })
}
