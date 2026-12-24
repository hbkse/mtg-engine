use crate::ids::DRYAD_OF_THE_ILYSIAN_GROVE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Dryad of the Ilysian Grove: You may play an additional land on each of your turns.
// Lands you control are every basic land type in addition to their other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRYAD_OF_THE_ILYSIAN_GROVE,
        "Dryad of the Ilysian Grove",
        "{2}{G}",
        &["Nymph", "Dryad"],
        2,
        4,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    // Rule 305.7: a land with a basic land type has its mana ability.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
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
    }))
}
