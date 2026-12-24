use crate::helpers::*;
use crate::ids::STARSCAPE_CLERIC;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Starscape Cleric: Offspring {2}{B} (You may pay an additional {2}{B} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// Flying
// This creature can't block.
// Whenever you gain life, each opponent loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARSCAPE_CLERIC,
        "Starscape Cleric",
        "{1}{B}",
        &["Bat", "Cleric"],
        2,
        1,
    )
    .offspring("{2}{B}")
    .with_keywords(&[Keyword::Flying])
    // Rule 509.1b: a restriction on blocking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever you gain life, each opponent loses 1 life."),
    )
}
