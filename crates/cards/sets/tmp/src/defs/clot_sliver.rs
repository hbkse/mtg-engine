use crate::helpers::*;
use crate::ids::CLOT_SLIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Clot Sliver: All Slivers have "{2}: Regenerate this permanent."
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOT_SLIVER, "Clot Sliver", "{1}{B}", &["Sliver"], 1, 1).with_ability(
        slivers_have(
            Ability::activated(vec![mana("{2}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{2}: Regenerate this permanent."),
        ),
    )
}
