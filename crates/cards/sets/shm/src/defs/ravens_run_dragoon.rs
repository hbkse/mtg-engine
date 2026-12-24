use crate::ids::RAVENS_RUN_DRAGOON;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Raven's Run Dragoon: This creature can't be blocked by black creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENS_RUN_DRAGOON,
        "Raven's Run Dragoon",
        "{2}{G/W}{G/W}",
        &["Elf", "Knight"],
        3,
        3,
    )
    // Rule 509.1b: a blocking restriction.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Black)),
    }))
}
