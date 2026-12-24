use crate::ids::LORD_OF_THE_UNREAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Lord of the Unreal: Illusion creatures you control get +1/+1 and have hexproof. (They can't be the targets of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    let illusions = || ObjectFilter::creature().subtype("Illusion").you_control();
    CardDefinition::creature(
        LORD_OF_THE_UNREAL,
        "Lord of the Unreal",
        "{U}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::anthem(illusions(), 1, 1))
    .with_ability(Ability::grant(illusions(), Keyword::Hexproof))
}
