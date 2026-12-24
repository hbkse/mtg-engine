use crate::ids::UNDERWORLD_RAGE_HOUND;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Underworld Rage-Hound: This creature attacks each combat if able.
// Escape—{3}{R}, Exile three other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERWORLD_RAGE_HOUND,
        "Underworld Rage-Hound",
        "{1}{R}",
        &["Elemental", "Dog"],
        3,
        1,
    )
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::escape("{3}{R}", 3))
    .with_ability(Ability::escapes_with_counters(
        CounterKind::PlusOnePlusOne,
        1,
    ))
}
