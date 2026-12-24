use crate::helpers::*;
use crate::ids::PESTERED_WELLGUARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pestered Wellguard: Whenever this creature becomes tapped, create a 1/1 blue and black Faerie creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PESTERED_WELLGUARD,
        "Pestered Wellguard",
        "{3}{U}",
        &["Merfolk", "Soldier"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::create_tokens(token("ecl", token_ids::FAERIE_1_1_BLUE_BLACK), 1),
        )
        .with_text("Whenever this creature becomes tapped, create a 1/1 blue and black Faerie creature token with flying."),
    )
}
