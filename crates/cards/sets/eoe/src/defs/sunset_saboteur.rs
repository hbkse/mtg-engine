use crate::helpers::*;
use crate::ids::SUNSET_SABOTEUR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::TargetSpec;

// Sunset Saboteur: Menace
// Ward—Discard a card.
// Whenever this creature attacks, put a +1/+1 counter on target creature an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSET_SABOTEUR,
        "Sunset Saboteur",
        "{1}{B}",
        &["Human", "Rogue"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::ward_with(
        ResolutionCost::Discard { count: 1 },
        "Discard a card.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature().opponent_controls()],
            plus_counter(0),
        )
        .with_text("Whenever this creature attacks, put a +1/+1 counter on target creature an opponent controls."),
    )
}
