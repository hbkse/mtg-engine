use crate::ids::MASTER_BIOMANCER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Master Biomancer: Each other creature you control enters with a number of additional +1/+1 counters on it equal to this creature's power and as a Mutant in addition to its other types.
pub fn card() -> CardDefinition {
    let others = ObjectFilter::creature().you_control().other();
    CardDefinition::creature(
        MASTER_BIOMANCER,
        "Master Biomancer",
        "{2}{G}{U}",
        &["Elf", "Wizard"],
        2,
        4,
    )
    // Rule 614.1c: the power as the creature enters.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: others.clone(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        },
        condition: None,
    }))
    .with_ability(Ability::Static(StaticAbility::EntersAs {
        filter: others,
        changes: CharacteristicChanges {
            add_subtypes: vec!["Mutant".to_string()],
            ..Default::default()
        },
    }))
}
