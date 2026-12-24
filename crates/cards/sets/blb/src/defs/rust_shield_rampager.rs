use crate::ids::RUST_SHIELD_RAMPAGER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Rust-Shield Rampager: Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// This creature can't be blocked by creatures with power 2 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUST_SHIELD_RAMPAGER,
        "Rust-Shield Rampager",
        "{3}{G}",
        &["Raccoon", "Warrior"],
        4,
        4,
    )
    .offspring("{2}")
    // Rule 509.1b: a restriction on blocking it.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
}
