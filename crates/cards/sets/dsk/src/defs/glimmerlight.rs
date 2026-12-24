use crate::helpers::*;
use crate::ids::GLIMMERLIGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Glimmerlight: When this Equipment enters, create a 1/1 white Glimmer enchantment creature token.
// Equipped creature gets +1/+1.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GLIMMERLIGHT, "Glimmerlight", "{2}", "{1}")
        .with_ability(Ability::when_enters(create_glimmer()).with_text(
            "When this Equipment enters, create a 1/1 white Glimmer enchantment creature token.",
        ))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
