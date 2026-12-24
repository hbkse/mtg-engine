use crate::helpers::*;
use crate::ids::VILIS_BROKER_OF_BLOOD;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vilis, Broker of Blood: Flying
// {B}, Pay 2 life: Target creature gets -1/-1 until end of turn.
// Whenever you lose life, draw that many cards. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILIS_BROKER_OF_BLOOD,
        "Vilis, Broker of Blood",
        "{5}{B}{B}{B}",
        &["Demon"],
        8,
        8,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::PayLife(2)],
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("{B}, Pay 2 life: Target creature gets -1/-1 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::loses_life(Who::You),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever you lose life, draw that many cards. (Damage causes loss of life.)"),
    )
}
