use crate::helpers::*;
use crate::ids::FIELD_OF_SOULS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Field of Souls: Whenever a nontoken creature is put into your graveyard from the battlefield, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIELD_OF_SOULS, "Field of Souls", "{2}{W}{W}")
        // Rule 400.3: "your graveyard" is its owner's.
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::creature().token(false).you_own()),
                vec![],
                Effect::create_tokens(token("m15", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
            )
            .with_text("Whenever a nontoken creature is put into your graveyard from the battlefield, create a 1/1 white Spirit creature token with flying."),
        )
}
