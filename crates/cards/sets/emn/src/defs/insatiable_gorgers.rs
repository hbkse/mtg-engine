use crate::ids::INSATIABLE_GORGERS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Insatiable Gorgers: This creature attacks each combat if able.
// Madness {3}{R} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSATIABLE_GORGERS,
        "Insatiable Gorgers",
        "{2}{R}{R}",
        &["Vampire", "Berserker"],
        5,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::madness("{3}{R}"))
}
