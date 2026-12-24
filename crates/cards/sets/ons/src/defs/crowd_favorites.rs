use crate::helpers::*;
use crate::ids::CROWD_FAVORITES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Crowd Favorites: {3}{W}: Tap target creature.
// {3}{W}: This creature gets +0/+5 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROWD_FAVORITES,
        "Crowd Favorites",
        "{6}{W}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}")],
            vec![TargetSpec::creature()],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{3}{W}: Tap target creature."),
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{W}")], vec![], Effect::pump_self(0, 5))
            .with_text("{3}{W}: This creature gets +0/+5 until end of turn."),
    )
}
