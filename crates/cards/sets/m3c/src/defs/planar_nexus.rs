use crate::helpers::*;
use crate::ids::PLANAR_NEXUS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::subtypes::LAND_TYPES;

// Planar Nexus: This land is every nonbasic land type. (Nonbasic land types include Cave, Desert, Gate, Lair, Locus, Mine, Power-Plant, Sphere, Tower, and Urza's.)
// {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    // Rule 205.3i: every land type but the five basic ones.
    let nonbasic = LAND_TYPES
        .iter()
        .filter(|t| !["Plains", "Island", "Swamp", "Mountain", "Forest"].contains(t))
        .map(|t| t.to_string())
        .collect();
    CardDefinition::land(PLANAR_NEXUS, "Planar Nexus")
        // Rule 604.3: a characteristic-defining ability, so in every zone.
        .with_ability(Ability::Static(StaticAbility::CharacteristicSubtypes(
            nonbasic,
        )))
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
