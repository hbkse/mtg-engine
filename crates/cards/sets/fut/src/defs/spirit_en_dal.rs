use crate::helpers::*;
use crate::ids::SPIRIT_EN_DAL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Spirit en-Dal: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Forecast — {1}{W}, Reveal this creature from your hand: Target creature gains shadow until end of turn. (Activate only during your upkeep and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPIRIT_EN_DAL, "Spirit en-Dal", "{2}{W}", &["Spirit"], 2, 1)
        .with_keywords(&[Keyword::Shadow])
        .with_ability(Ability::forecast(
            vec![mana("{1}{W}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Shadow),
            "Forecast — {1}{W}, Reveal this creature from your hand: Target creature gains shadow until end of turn. (Activate only during your upkeep and only once each turn.)",
        ))
}
