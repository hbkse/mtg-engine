use crate::ids::LAVABRINK_VENTURER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Lavabrink Venturer: As this creature enters, choose odd or even. (Zero is even.) This creature has protection from each mana value of the chosen quality.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAVABRINK_VENTURER,
        "Lavabrink Venturer",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    // Rule 607.2f: the choice of words and the protection are linked.
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::OddOrEven))
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).chosen_parity(),
    ))
}
