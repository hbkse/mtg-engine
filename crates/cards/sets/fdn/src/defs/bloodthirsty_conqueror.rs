use crate::ids::BLOODTHIRSTY_CONQUEROR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Bloodthirsty Conqueror: Flying, deathtouch. Whenever an opponent loses life, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODTHIRSTY_CONQUEROR,
        "Bloodthirsty Conqueror",
        "{3}{B}{B}",
        &["Vampire", "Knight"],
        5,
        5,
    )
    .with_keywords(&[Flying, Deathtouch])
    .with_ability(Ability::triggered(
        Trigger::loses_life(Who::Opponent),
        vec![],
        Effect::GainLife {
            player: PlayerRef::Controller,
            amount: Amount::EventAmount,
        },
    ).with_text("Whenever an opponent loses life, you gain that much life. (Damage causes loss of life.)"))
}
