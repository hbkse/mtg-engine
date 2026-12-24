use crate::helpers::*;
use crate::ids::OUTLAWS_MERRIMENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Outlaws' Merriment: At the beginning of your upkeep, choose one at random. Create a red and white creature token with those characteristics.
// • 3/1 Human Warrior with trample and haste.
// • 2/1 Human Cleric with lifelink and haste.
// • 1/2 Human Rogue with haste and "When this token enters, it deals 1 damage to any target."
pub fn card() -> CardDefinition {
    let make = |t| (vec![], Effect::create_tokens(token("eld", t), 1));
    CardDefinition::enchantment(OUTLAWS_MERRIMENT, "Outlaws' Merriment", "{1}{R}{W}{W}").with_ability(
        // Rules 700.2 / 700.2b: the mode is chosen at random as the ability
        // is put on the stack.
        Ability::triggered_modal(
            Trigger::your_upkeep(),
            None,
            vec![
                make(token_ids::HUMAN_WARRIOR_3_1_WHITE_RED),
                make(token_ids::HUMAN_CLERIC_2_1_WHITE_RED),
                make(token_ids::HUMAN_ROGUE_1_2_WHITE_RED),
            ],
            false,
        )
        .modes_at_random()
        .with_text("At the beginning of your upkeep, choose one at random. Create a red and white creature token with those characteristics."),
    )
}
