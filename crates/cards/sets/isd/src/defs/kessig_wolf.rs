use crate::helpers::*;
use crate::ids::KESSIG_WOLF;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kessig Wolf: {1}{R}: This creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KESSIG_WOLF, "Kessig Wolf", "{2}{R}", &["Wolf"], 3, 1).with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::FirstStrike),
        )
        .with_text("{1}{R}: This creature gains first strike until end of turn."),
    )
}
