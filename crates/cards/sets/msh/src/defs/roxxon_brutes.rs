use crate::helpers::*;
use crate::ids::ROXXON_BRUTES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Roxxon Brutes: Menace (This creature can't be blocked except by two or more creatures.)
// Whenever you draw your second card each turn, put a +1/+1 counter on target creature.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROXXON_BRUTES,
        "Roxxon Brutes",
        "{4}{B}",
        &["Human", "Berserker", "Villain"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::creature()],
            plus_counter(0),
        )
        .with_text(
            "Whenever you draw your second card each turn, put a +1/+1 counter on target creature.",
        ),
    )
    .with_ability(Ability::typecycling("Basic land", "{2}"))
}
