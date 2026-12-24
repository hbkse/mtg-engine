use crate::helpers::*;
use crate::ids::GENERAL_CHANG_COLD_WARRIOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// General Chang, Cold Warrior: {1}, Sacrifice a creature: Put a +1/+1 counter on each Klingon you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GENERAL_CHANG_COLD_WARRIOR,
        "General Chang, Cold Warrior",
        "{B}",
        &["Klingon", "Warrior", "Officer"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            plus_one_counter_on(Objects::Matching(
                ObjectFilter::permanent().subtype("Klingon").you_control(),
            )),
        )
        .with_text("{1}, Sacrifice a creature: Put a +1/+1 counter on each Klingon you control."),
    )
}
