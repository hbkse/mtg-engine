use crate::ids::BLOODLETTER_OF_ACLAZOTZ;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;

// Bloodletter of Aclazotz: Flying
// If an opponent would lose life during your turn, they lose twice that much life instead. (Damage causes loss of life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOODLETTER_OF_ACLAZOTZ,
        "Bloodletter of Aclazotz",
        "{1}{B}{B}{B}",
        &["Vampire", "Demon"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    // Rules 614.1a / 120.3a: the life lost, not the damage dealt.
    .with_ability(Ability::as_long_as(
        Condition::YourTurn,
        StaticAbility::Replace {
            event: ProposedEvent::life_lost(Who::Opponent),
            instead: Instead::Double,
        },
    ))
}
