use crate::helpers::*;
use crate::ids::RELIC_AMULET;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Relic Amulet: Whenever you cast an instant, sorcery, or Wizard spell, put a charge counter on this artifact.
// {2}, {T}, Remove all charge counters from this artifact: It deals that much damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RELIC_AMULET, "Relic Amulet", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().any_of(vec![
                        ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
                        ObjectFilter::spell().with(Predicate::Subtype(vec!["Wizard".to_string()])),
                    ]),
                ),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: named("charge"),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever you cast an instant, sorcery, or Wizard spell, put a charge counter on this artifact."),
        )
        // Rules 107.3c / 602.2b: "all" is fixed as it's activated, before
        // the costs are paid; "that much" is X.
        .with_ability(
            Ability::Activated(ActivatedAbility {
                x_is: Some(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("charge")),
                }),
                ..ActivatedAbility::new(
                    vec![
                        Cost::Mana(cost("{2}")),
                        Cost::Tap,
                        Cost::RemoveXCounters(named("charge")),
                    ],
                    vec![TargetSpec::creature()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::X,
                    },
                )
            })
            .with_text("{2}, {T}, Remove all charge counters from this artifact: It deals that much damage to target creature."),
        )
}
