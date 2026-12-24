use crate::helpers::*;
use crate::ids::PALIANO_VANGUARD;
use mtg_engine_core::card::CardDefinition;

// Paliano Vanguard: Draft this card face up.
// As you draft a creature card, you may reveal it, note its creature types, then turn this card face down.
// Other creatures you control of a type you noted for cards named Paliano Vanguard get +1/+1.
pub fn card() -> CardDefinition {
    // No creature type was noted as it was drafted, so "Other creatures you
    // control of a type you noted for cards named Paliano Vanguard get +1/+1"
    // applies to none.
    CardDefinition::creature(
        PALIANO_VANGUARD,
        "Paliano Vanguard",
        "{1}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(refers_to_the_draft())
}
