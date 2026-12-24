use crate::helpers::*;
use crate::ids::MOONWING_MOTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Moonwing Moth: Flying
// {W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOONWING_MOTH,
        "Moonwing Moth",
        "{1}{W}{W}",
        &["Insect"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{W}")], vec![], Effect::pump_self(0, 1))
            .with_text("{W}: This creature gets +0/+1 until end of turn."),
    )
}
