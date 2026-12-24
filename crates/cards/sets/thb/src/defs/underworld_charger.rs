use crate::ids::UNDERWORLD_CHARGER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Underworld Charger: This creature can't block.
// Escape—{4}{B}, Exile three other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with two +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDERWORLD_CHARGER,
        "Underworld Charger",
        "{2}{B}",
        &["Nightmare", "Horse"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::escape("{4}{B}", 3))
    .with_ability(Ability::escapes_with_counters(
        CounterKind::PlusOnePlusOne,
        2,
    ))
}
