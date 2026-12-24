use crate::ids::HARMONIC_PRODIGY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Harmonic Prodigy: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// If a triggered ability of a Shaman or another Wizard you control triggers, that ability triggers an additional time.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARMONIC_PRODIGY,
        "Harmonic Prodigy",
        "{1}{R}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .with_ability(Ability::prowess())
    // Rule 603.2d. "Another" is said of the Wizards only: were it a Shaman,
    // its own triggered abilities would count.
    .with_ability(Ability::Static(StaticAbility::triggers_additional_time(
        ObjectFilter::permanent().you_control().any_of(vec![
            ObjectFilter::permanent().subtype("Shaman"),
            ObjectFilter::permanent().subtype("Wizard").other(),
        ]),
    )))
}
