use crate::ids::ARCANE_EPIPHANY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Arcane Epiphany: This spell costs {1} less to cast if you control a Wizard. Draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ARCANE_EPIPHANY, "Arcane Epiphany", "{3}{U}{U}")
        .with_ability(Ability::CostsLess {
            amount: 1,
            per: None,
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::Aggregate {
                    over: Objects::Matching(
                        ObjectFilter::permanent().subtype("Wizard").you_control(),
                    ),
                    what: Aggregate::Count,
                },
                n: 1,
            }),
        })
        .spell(vec![], Effect::draw(3))
}
