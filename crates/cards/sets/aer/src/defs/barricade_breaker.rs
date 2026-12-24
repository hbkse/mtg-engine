use crate::ids::BARRICADE_BREAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Barricade Breaker: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARRICADE_BREAKER,
        "Barricade Breaker",
        "{7}",
        &["Juggernaut"],
        7,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::improvise())
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
