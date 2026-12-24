use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

/// Cursed (rule 111.10j): a colorless Aura Role enchantment token with
/// enchant creature and "Enchanted creature has base power and toughness
/// 1/1." (layer 7b, 613.4b).
pub fn token() -> CardDefinition {
    CardDefinition::role_token("Cursed").with_ability(Ability::Static(
        StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached(),
            changes: CharacteristicChanges {
                set_base_pt: Some((1, 1)),
                ..Default::default()
            },
        },
    ))
}
