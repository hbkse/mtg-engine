use crate::ids::PRISMATIC_OMEN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Prismatic Omen: Lands you control are every basic land type in addition to their other types.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRISMATIC_OMEN, "Prismatic Omen", "{1}{G}").with_ability(
        // Rule 305.7: a land with a basic land type has its mana ability.
        Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            changes: CharacteristicChanges {
                add_subtypes: ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                    .iter()
                    .map(|s| s.to_string())
                    .collect(),
                ..Default::default()
            },
        }),
    )
}
