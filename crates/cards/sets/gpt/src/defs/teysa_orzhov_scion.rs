use crate::helpers::*;
use crate::ids::TEYSA_ORZHOV_SCION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Teysa, Orzhov Scion: Sacrifice three white creatures: Exile target creature.
// Whenever another black creature you control dies, create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEYSA_ORZHOV_SCION,
        "Teysa, Orzhov Scion",
        "{1}{W}{B}",
        &["Human", "Advisor"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::sacrifice_permanents(
                creatures_you_control().color(Color::White),
                3,
                vec![],
            )],
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("Sacrifice three white creatures: Exile target creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().color(Color::Black).other()),
            vec![],
            Effect::create_tokens(token("gpt", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("Whenever another black creature you control dies, create a 1/1 white Spirit creature token with flying."),
    )
}
