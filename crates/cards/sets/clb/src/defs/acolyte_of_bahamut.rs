use crate::helpers::*;
use crate::ids::ACOLYTE_OF_BAHAMUT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Acolyte of Bahamut: Commander creatures you own have "The first Dragon spell you cast each turn costs {2} less to cast."
pub fn card() -> CardDefinition {
    // Rule 601.2f: judged for the player who controls the commander creature.
    background(ACOLYTE_OF_BAHAMUT, "Acolyte of Bahamut", "{1}{G}").with_ability(
        commander_creatures_have(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell()
                .nth_among_spells_this_turn(1, ObjectFilter::spell().subtype("Dragon")),
            amount: 2,
            per: None,
        })),
    )
}
