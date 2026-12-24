use crate::ids::TIMELY_WARD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Timely Ward: You may cast this spell as though it had flash if it targets a commander.
// Enchant creature
// Enchanted creature has indestructible.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TIMELY_WARD,
        "Timely Ward",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    // Rule 903.3: outside a Commander game nothing is a commander, so this
    // never holds.
    .with_ability(Ability::FlashIf(Condition::Matches {
        what: Objects::Target(0),
        filter: ObjectFilter::creature().commander(),
    }))
    .with_ability(Ability::grant(
        ObjectFilter::attached(),
        Keyword::Indestructible,
    ))
}
