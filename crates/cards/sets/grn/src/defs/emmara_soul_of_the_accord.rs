use crate::helpers::*;
use crate::ids::EMMARA_SOUL_OF_THE_ACCORD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Emmara, Soul of the Accord: Whenever Emmara becomes tapped, create a 1/1 white Soldier creature token with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMMARA_SOUL_OF_THE_ACCORD,
        "Emmara, Soul of the Accord",
        "{G}{W}",
        &["Elf", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![],
            Effect::create_tokens(token("grn", token_ids::SOLDIER_1_1_WHITE_LIFELINK), 1),
        )
        .with_text("Whenever Emmara becomes tapped, create a 1/1 white Soldier creature token with lifelink."),
    )
}
