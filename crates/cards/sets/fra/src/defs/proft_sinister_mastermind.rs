use crate::helpers::*;
use crate::ids::PROFT_SINISTER_MASTERMIND;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Proft, Sinister Mastermind: Threshold — You can't cast this spell unless there are seven or more cards in your graveyard. Menace {B}, Discard this card: Target creature gets -3/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROFT_SINISTER_MASTERMIND,
        "Proft, Sinister Mastermind",
        "{2}{B}",
        &["Human", "Rogue"],
        5,
        5,
    )
    .legendary()
    // Rule 604.6: works from wherever it could be cast.
    .with_ability(Ability::CastOnly(threshold()))
    .with_keywords(&[Menace])
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::DiscardThis],
            vec![TargetSpec::creature()],
            Effect::pump(0, -3, -1),
        )
        .with_text("{B}, Discard this card: Target creature gets -3/-1 until end of turn."),
    )
}
