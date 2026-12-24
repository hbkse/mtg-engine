use crate::ids::WAR_HORN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// War Horn: Attacking creatures you control get +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WAR_HORN, "War Horn", "{3}").with_ability(Ability::anthem(
        ObjectFilter::creature().attacking().you_control(),
        1,
        0,
    ))
}
