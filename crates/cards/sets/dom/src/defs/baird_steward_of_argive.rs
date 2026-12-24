use crate::ids::BAIRD_STEWARD_OF_ARGIVE;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Baird, Steward of Argive: Vigilance
// Creatures can't attack you or planeswalkers you control unless their controller pays {1} for each of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAIRD_STEWARD_OF_ARGIVE,
        "Baird, Steward of Argive",
        "{2}{W}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    // Rule 508.1h.
    .with_ability(Ability::Static(
        StaticAbility::cost_to_attack(
            ObjectFilter::creature(),
            Who::You,
            ManaCost::parse("{1}").unwrap(),
        )
        .or_planeswalkers(),
    ))
}
