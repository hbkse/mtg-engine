use crate::ids::ONE_WITH_THE_STARS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// One with the Stars: Enchant creature or enchantment. Enchanted permanent is an enchantment and loses all other card types. (It still has its abilities, but it's no longer a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ONE_WITH_THE_STARS,
        "One with the Stars",
        "{3}{U}",
        ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Enchantment]),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_types: Some(vec![CardType::Enchantment]),
            ..Default::default()
        },
    }))
}
