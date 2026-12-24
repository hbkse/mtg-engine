use crate::ids::SOOTWALKERS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Sootwalkers: This creature can't be blocked by white creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOOTWALKERS,
        "Sootwalkers",
        "{2}{B/R}{B/R}",
        &["Elemental", "Rogue"],
        3,
        3,
    )
    // Rule 509.1b: a blocking restriction.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::White)),
    }))
}
