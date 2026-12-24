use crate::helpers::*;
use crate::ids::NEW_PRAHV_GUILDMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// New Prahv Guildmage: {W}{U}: Target creature gains flying until end of turn.
// {3}{W}{U}: Detain target nonland permanent an opponent controls. (Until your next turn, that permanent can't attack or block and its activated abilities can't be activated.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEW_PRAHV_GUILDMAGE,
        "New Prahv Guildmage",
        "{W}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}{U}")],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("{W}{U}: Target creature gains flying until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}{U}")],
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::detain(Objects::Target(0)),
        )
        .with_text("{3}{W}{U}: Detain target nonland permanent an opponent controls."),
    )
}
