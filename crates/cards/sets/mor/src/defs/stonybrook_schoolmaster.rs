use crate::helpers::*;
use crate::ids::STONYBROOK_SCHOOLMASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Stonybrook Schoolmaster: Whenever this creature becomes tapped, you may create a 1/1 blue Merfolk Wizard creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONYBROOK_SCHOOLMASTER,
        "Stonybrook Schoolmaster",
        "{2}{W}",
        &["Merfolk", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("mor", token_ids::MERFOLK_WIZARD),
                    1,
                )),
            },
        )
        .with_text("Whenever this creature becomes tapped, you may create a 1/1 blue Merfolk Wizard creature token."),
    )
}
