use crate::helpers::*;
use crate::ids::GREATER_FORGELING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Greater Forgeling: {1}{R}: This creature gets +3/-3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GREATER_FORGELING,
        "Greater Forgeling",
        "{3}{R}{R}",
        &["Elemental"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(3, -3))
            .with_text("{1}{R}: This creature gets +3/-3 until end of turn."),
    )
}
