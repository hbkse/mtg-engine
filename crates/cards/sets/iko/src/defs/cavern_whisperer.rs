use crate::helpers::*;
use crate::ids::CAVERN_WHISPERER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cavern Whisperer: Mutate {3}{B} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Menace (This creature can't be blocked except by two or more creatures.)
// Whenever this creature mutates, each opponent discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVERN_WHISPERER,
        "Cavern Whisperer",
        "{4}{B}",
        &["Nightmare"],
        4,
        4,
    )
    .mutate("{3}{B}")
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_mutates(),
            vec![],
            discard_for(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever this creature mutates, each opponent discards a card."),
    )
}
