use crate::ids::DILIGENT_ZOOKEEPER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Diligent Zookeeper: Each non-Human creature you control gets +1/+1 for each of its creature types, to a maximum of 10.
pub fn card() -> CardDefinition {
    // Rules 611.3a / 613.4c: counted for each creature it affects.
    let its_types = Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::CreatureTypes,
    };
    let bonus = Amount::IfElse {
        condition: Box::new(Condition::AmountAtLeast {
            amount: its_types.clone(),
            n: 10,
        }),
        then: Box::new(Amount::Fixed(10)),
        otherwise: Box::new(its_types),
    };
    CardDefinition::creature(
        DILIGENT_ZOOKEEPER,
        "Diligent Zookeeper",
        "{3}{G}",
        &["Human", "Citizen", "Ally"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::creature().you_control().not_subtype("Human"),
        power: bonus.clone(),
        toughness: bonus,
    }))
}
