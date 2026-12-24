use crate::ids::STORIED_VETERAN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Storied Veteran: This creature can't block.
// You may cast this card from your graveyard. If you do, it enters with a finality counter on it. (If a creature with a finality counter on it would die, exile it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORIED_VETERAN,
        "Storied Veteran",
        "{B}",
        &["Klingon", "Advisor"],
        2,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![]))
    // Rule 122.1h: the finality counter, only when cast from the graveyard.
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::finality(),
        count: 1.into(),
        condition: Some(Condition::CastFromGraveyard),
    }))
}
