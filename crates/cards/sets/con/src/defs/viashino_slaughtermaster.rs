use crate::helpers::*;
use crate::ids::VIASHINO_SLAUGHTERMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Viashino Slaughtermaster: Double strike
// {B}{G}: This creature gets +1/+1 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIASHINO_SLAUGHTERMASTER,
        "Viashino Slaughtermaster",
        "{1}{R}",
        &["Lizard", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::Activated(ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::new(vec![mana("{B}{G}")], vec![], Effect::pump_self(1, 1))
        })
        .with_text(
            "{B}{G}: This creature gets +1/+1 until end of turn. Activate only once each turn.",
        ),
    )
}
