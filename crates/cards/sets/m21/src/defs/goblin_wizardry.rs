use crate::helpers::*;
use crate::ids::GOBLIN_WIZARDRY;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goblin Wizardry: Create two 1/1 red Goblin Wizard creature tokens with prowess. (Whenever you cast a noncreature spell, they get +1/+1 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GOBLIN_WIZARDRY, "Goblin Wizardry", "{3}{R}").spell(
        vec![],
        Effect::create_tokens(token("m21", token_ids::GOBLIN_WIZARD), 2),
    )
}
