use crate::ids::LAY_CLAIM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Lay Claim: Enchant permanent
// You control enchanted permanent.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LAY_CLAIM,
        "Lay Claim",
        "{5}{U}{U}",
        ObjectFilter::permanent(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(Ability::cycling("{2}"))
}
