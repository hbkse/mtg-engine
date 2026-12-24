use crate::helpers::*;
use crate::ids::LIGHTNING_WOLF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Lightning Wolf: {1}{R}: This creature gains first strike until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LIGHTNING_WOLF, "Lightning Wolf", "{3}{R}", &["Wolf"], 4, 3)
    .with_ability(Ability::activated_sorcery(
        vec![mana("{1}{R}")],
        vec![],
        Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
    )
    .with_text("{1}{R}: This creature gains first strike until end of turn. Activate only as a sorcery."))
}
