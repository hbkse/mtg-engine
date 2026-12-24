use crate::ids::MOX_JET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::Black;

// Mox Jet: {T}: Add {B}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MOX_JET, "Mox Jet", "{0}").with_ability(Ability::tap_for_mana(Black))
}
