use crate::helpers::*;
use crate::ids::SHINEN_OF_STARS_LIGHT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Shinen of Stars' Light: First strike
// Channel — {1}{W}, Discard this card: Target creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHINEN_OF_STARS_LIGHT, "Shinen of Stars' Light", "{2}{W}", &["Spirit"], 2, 1)
.with_keywords(&[Keyword::FirstStrike])
.with_ability(channel("{1}{W}", vec![TargetSpec::creature()], Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike), "Channel — {1}{W}, Discard this card: Target creature gains first strike until end of turn."))
}
