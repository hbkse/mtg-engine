use crate::helpers::*;
use crate::ids::ARROW_VOLLEY_TRAP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arrow Volley Trap: If four or more creatures are attacking, you may pay {1}{W} rather than pay this spell's mana cost.
// Arrow Volley Trap deals 5 damage divided as you choose among any number of target attacking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARROW_VOLLEY_TRAP, "Arrow Volley Trap", "{3}{W}{W}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{1}{W}"),
            condition: Some(Condition::AmountAtLeast {
                amount: count(ObjectFilter::creature().attacking()),
                n: 4,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            // Rule 601.2d: the division is announced with the targets.
            vec![
                TargetSpec::object(ObjectFilter::creature().attacking())
                    .any_number()
                    .divided(5),
            ],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
}
