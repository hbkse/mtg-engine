use crate::helpers::*;
use crate::ids::HONDEN_OF_LIFES_WEB;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;

// Honden of Life's Web: At the beginning of your upkeep, create a 1/1 colorless Spirit creature token for each Shrine you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HONDEN_OF_LIFES_WEB, "Honden of Life's Web", "{4}{G}")
.with_subtypes(&["Shrine"])
.legendary()
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::create_tokens_for(PlayerRef::Controller, token("chk", token_ids::SPIRIT_1_1_COLORLESS), shrines_you_control())).with_text("At the beginning of your upkeep, create a 1/1 colorless Spirit creature token for each Shrine you control."))
}
