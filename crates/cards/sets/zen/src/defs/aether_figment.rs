use crate::ids::AETHER_FIGMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Aether Figment: Kicker {3} (You may pay an additional {3} as you cast this spell.)
// If this creature was kicked, it enters with two +1/+1 counters on it.
// This creature can't be blocked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AETHER_FIGMENT,
        "Aether Figment",
        "{1}{U}",
        &["Illusion"],
        1,
        1,
    )
    .with_ability(Ability::kicker("{3}"))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(2),
        condition: Some(Condition::Kicked),
    }))
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
}
