use crate::helpers::*;
use crate::ids::MARDU_SHADOWSPEAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Mardu Shadowspear: Whenever this creature attacks, each opponent loses 1 life.
// Dash {1}{B} (You may cast this spell for its dash cost. If you do, it gains haste, and it's returned from the battlefield to its owner's hand at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARDU_SHADOWSPEAR,
        "Mardu Shadowspear",
        "{B}",
        &["Human", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            lose(1, PlayerRef::EachOpponent),
        )
        .with_text("Whenever this creature attacks, each opponent loses 1 life."),
    )
    .dash("{1}{B}")
}
