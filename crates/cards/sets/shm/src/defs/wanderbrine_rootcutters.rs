use crate::ids::WANDERBRINE_ROOTCUTTERS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Wanderbrine Rootcutters: This creature can't be blocked by green creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERBRINE_ROOTCUTTERS,
        "Wanderbrine Rootcutters",
        "{2}{U/B}{U/B}",
        &["Merfolk", "Rogue"],
        3,
        3,
    )
    // Rule 509.1b: a blocking restriction.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Green)),
    }))
}
