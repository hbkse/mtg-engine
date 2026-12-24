use crate::helpers::*;
use crate::ids::MINOTAUR_SURESHOT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Minotaur Sureshot: Reach (This creature can block creatures with flying.)
// {1}{R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINOTAUR_SURESHOT,
        "Minotaur Sureshot",
        "{2}{R}",
        &["Minotaur", "Archer"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
}
