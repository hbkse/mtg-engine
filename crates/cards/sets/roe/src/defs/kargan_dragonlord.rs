use crate::helpers::*;
use crate::ids::KARGAN_DRAGONLORD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kargan Dragonlord: Level up {R} ({R}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 4-7
// 4/4
// Flying
// LEVEL 8+
// 8/8
// Flying, trample
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARGAN_DRAGONLORD,
        "Kargan Dragonlord",
        "{R}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_ability(Ability::level_up("{R}"))
    .level_band(4, Some(7), 4, 4, vec![Ability::Keyword(Keyword::Flying)])
    .level_band(
        8,
        None,
        8,
        8,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::Keyword(Keyword::Trample),
            Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
                .with_text("{R}: This creature gets +1/+0 until end of turn."),
        ],
    )
}
