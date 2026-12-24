use crate::helpers::*;
use crate::ids::HAMZA_GUARDIAN_OF_ARASHIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Hamza, Guardian of Arashin: This spell costs {1} less to cast for each creature you control with a +1/+1 counter on it.
// Creature spells you cast cost {1} less to cast for each creature you control with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    let grown = || creatures_you_control().with_counter(CounterKind::PlusOnePlusOne);
    CardDefinition::creature(
        HAMZA_GUARDIAN_OF_ARASHIN,
        "Hamza, Guardian of Arashin",
        "{4}{G}{W}",
        &["Elephant", "Warrior"],
        5,
        5,
    )
    .legendary()
    // Rule 118.7a: only the generic mana.
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(grown()),
        condition: None,
    })
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Creature),
        amount: 1,
        per: Some(grown()),
    }))
}
