use crate::helpers::*;
use crate::ids::PHANTASMAL_FIEND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// Phantasmal Fiend: {B}: This creature gets +1/-1 until end of turn.
// {1}{U}: Switch this creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTASMAL_FIEND,
        "Phantasmal Fiend",
        "{3}{B}",
        &["Illusion"],
        1,
        5,
    )
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::pump_self(1, -1))
            .with_text("{B}: This creature gets +1/-1 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}")],
            vec![],
            Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::SwitchPowerToughness),
        )
        .with_text("{1}{U}: Switch this creature's power and toughness until end of turn."),
    )
}
