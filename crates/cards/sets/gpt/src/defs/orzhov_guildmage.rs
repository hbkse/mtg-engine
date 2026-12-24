use crate::helpers::*;
use crate::ids::ORZHOV_GUILDMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Orzhov Guildmage: ({W/B} can be paid with either {W} or {B}.)
// {2}{W}: Target player gains 1 life.
// {2}{B}: Each player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORZHOV_GUILDMAGE,
        "Orzhov Guildmage",
        "{W/B}{W/B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![TargetSpec::player()],
            Effect::GainLife {
                player: PlayerRef::Target(0),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{2}{W}: Target player gains 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}")],
            vec![],
            Effect::LoseLife {
                player: PlayerRef::EachPlayer,
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{2}{B}: Each player loses 1 life."),
    )
}
