use crate::helpers::*;
use crate::ids::BURNOUT_BASHTRONAUT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Burnout Bashtronaut: Menace
// Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// {2}: This creature gets +1/+0 until end of turn.
// Max speed — This creature has double strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BURNOUT_BASHTRONAUT,
        "Burnout Bashtronaut",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::start_your_engines())
    .with_ability(
        Ability::activated(vec![mana("{2}")], vec![], Effect::pump_self(1, 0))
            .with_text("{2}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(Ability::max_speed(Ability::Keyword(Keyword::DoubleStrike)))
}
