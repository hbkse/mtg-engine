use crate::ids::GHASTLY_GLOOMHUNTER;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ghastly Gloomhunter: Kicker {3}{B}
// Flying, lifelink
// If this creature was kicked, it enters with two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GHASTLY_GLOOMHUNTER,
        "Ghastly Gloomhunter",
        "{1}{B}",
        &["Zombie", "Bat"],
        1,
        1,
    )
    .with_ability(Ability::kicker("{3}{B}"))
    .with_keywords(&[Flying, Lifelink])
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::Kicked),
    }))
}
