use crate::helpers::*;
use crate::ids::IRON_HILLS_BLACKSMITH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Iron Hills Blacksmith: Double strike
// When this creature enters, create a colorless Equipment artifact token named Axe with "Equipped creature gets +1/+0" and equip {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_HILLS_BLACKSMITH,
        "Iron Hills Blacksmith",
        "{1}{W}",
        &["Dwarf", "Artificer"],
        1,
        1,
    )
    .with_keywords(&[DoubleStrike])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("hob", token_ids::AXE), 1))
            .with_text("When this creature enters, create a colorless Equipment artifact token named Axe with \"Equipped creature gets +1/+0\" and equip {2}."),
    )
}
