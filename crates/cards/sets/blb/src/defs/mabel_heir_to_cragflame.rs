use crate::helpers::*;
use crate::ids::MABEL_HEIR_TO_CRAGFLAME;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Mabel, Heir to Cragflame: Other Mice you control get +1/+1.
// When Mabel enters, create Cragflame, a legendary colorless Equipment artifact token with "Equipped creature gets +1/+1 and has vigilance, trample, and haste" and equip {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MABEL_HEIR_TO_CRAGFLAME,
        "Mabel, Heir to Cragflame",
        "{1}{R}{W}",
        &["Mouse", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Mouse").you_control().other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("blb", token_ids::CRAGFLAME), 1),
        )
        .with_text("When Mabel enters, create Cragflame, a legendary colorless Equipment artifact token with \"Equipped creature gets +1/+1 and has vigilance, trample, and haste\" and equip {2}."),
    )
}
