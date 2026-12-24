use crate::ids::FRACTURED_POWERSTONE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Fractured Powerstone: {T}: Add {C}.
// {T}: Roll the planar die. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FRACTURED_POWERSTONE, "Fractured Powerstone", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        // Rule 901.9: the planar die is rolled in a Planechase game; in any other
        // this does nothing (ruling).
        .with_ability(
            Ability::activated_sorcery(vec![Cost::Tap], vec![], Effect::seq(vec![]))
                .with_text("{T}: Roll the planar die. Activate only as a sorcery."),
        )
}
