use crate::helpers::*;
use crate::ids::SPECTER_OF_THE_FENS;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Specter of the Fens: Flying
// {5}{B}: Target opponent loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPECTER_OF_THE_FENS,
        "Specter of the Fens",
        "{3}{B}",
        &["Specter"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{5}{B}")],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
        )
        .with_text("{5}{B}: Target opponent loses 2 life and you gain 2 life."),
    )
}
