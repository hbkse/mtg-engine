use crate::helpers::*;
use crate::ids::EVOLVING_ADAPTIVE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Evolving Adaptive: This creature enters with an oil counter on it.
// This creature gets +1/+1 for each oil counter on it.
// Whenever another creature you control enters, if that creature has greater power or toughness than this creature, put an oil counter on this creature.
pub fn card() -> CardDefinition {
    let this_quantity = |what: Quantity| {
        Box::new(Amount::Plus(
            Box::new(Amount::Quantity {
                of: Objects::This,
                what,
            }),
            1,
        ))
    };
    // Rule 603.4: checked as it triggers and again as it resolves.
    let greater = Condition::Any(vec![
        Condition::Matches {
            what: Objects::Triggering,
            filter: ObjectFilter::creature().with(Predicate::PowerAmount {
                min: Some(this_quantity(Quantity::Power)),
                max: None,
            }),
        },
        Condition::Matches {
            what: Objects::Triggering,
            filter: ObjectFilter::creature().with(Predicate::ToughnessAmount {
                min: Some(this_quantity(Quantity::Toughness)),
                max: None,
            }),
        },
    ]);
    CardDefinition::creature(
        EVOLVING_ADAPTIVE,
        "Evolving Adaptive",
        "{G}",
        &["Phyrexian", "Warrior"],
        0,
        0,
    )
    .with_ability(enters_with_oil(1))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: oil_on_this(),
        toughness: oil_on_this(),
    }))
    .with_ability(
        Ability::triggered_if(
            another_creature_enters(),
            greater,
            vec![],
            put_counters(Objects::This, oil(), 1),
        )
        .with_text("Whenever another creature you control enters, if that creature has greater power or toughness than this creature, put an oil counter on this creature."),
    )
}
