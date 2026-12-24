use crate::helpers::*;
use crate::ids::ERKENBRAND_LORD_OF_WESTFOLD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Erkenbrand, Lord of Westfold: Whenever Erkenbrand or another Human you control enters, creatures you control get +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ERKENBRAND_LORD_OF_WESTFOLD, "Erkenbrand, Lord of Westfold", "{3}{R}", &["Human", "Soldier"], 3, 3)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Human").you_control().other(),
            ])),
            vec![],
            pump_all(creatures_you_control(), Amount::Fixed(1)),
        )
        .with_text("Whenever Erkenbrand or another Human you control enters, creatures you control get +1/+0 until end of turn."),
    )
}
