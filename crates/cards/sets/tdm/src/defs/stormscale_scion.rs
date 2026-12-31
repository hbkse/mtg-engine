use crate::ids::STORMSCALE_SCION;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Stormscale Scion: Flying
// Other Dragons you control get +1/+1.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. Copies become tokens.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMSCALE_SCION,
        "Stormscale Scion",
        "{4}{R}{R}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Dragon")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability(Ability::storm())
}
