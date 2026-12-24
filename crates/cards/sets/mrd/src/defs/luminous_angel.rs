use crate::helpers::*;
use crate::ids::LUMINOUS_ANGEL;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Luminous Angel: Flying
// At the beginning of your upkeep, you may create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LUMINOUS_ANGEL, "Luminous Angel", "{4}{W}{W}{W}", &["Angel"], 4, 4)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::Optional { effect: Box::new(Effect::create_tokens(token("mrd", token_ids::SPIRIT_1_1_WHITE_FLYING), 1)) }).with_text("At the beginning of your upkeep, you may create a 1/1 white Spirit creature token with flying."))
}
