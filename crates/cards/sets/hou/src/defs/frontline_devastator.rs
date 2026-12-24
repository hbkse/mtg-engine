use crate::helpers::*;
use crate::ids::FRONTLINE_DEVASTATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Afflict 2 (Whenever this creature becomes blocked, defending player loses 2 life.)
// {1}{R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FRONTLINE_DEVASTATOR,
        "Frontline Devastator",
        "{3}{R}",
        &["Zombie", "Minotaur", "Warrior"],
        3,
        3,
    )
    .with_ability(Ability::afflict(2))
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
}
