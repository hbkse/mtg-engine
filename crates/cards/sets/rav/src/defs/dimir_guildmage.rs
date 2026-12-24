use crate::helpers::*;
use crate::ids::DIMIR_GUILDMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dimir Guildmage: ({U/B} can be paid with either {U} or {B}.)
// {3}{U}: Target player draws a card. Activate only as a sorcery.
// {3}{B}: Target player discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIMIR_GUILDMAGE,
        "Dimir Guildmage",
        "{U/B}{U/B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .activate_only_as_sorcery()
        .with_text("{3}{U}: Target player draws a card. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{B}")],
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .activate_only_as_sorcery()
        .with_text("{3}{B}: Target player discards a card. Activate only as a sorcery."),
    )
}
