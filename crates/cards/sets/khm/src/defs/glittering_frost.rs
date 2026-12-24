use crate::helpers::*;
use crate::ids::GLITTERING_FROST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Glittering Frost: Enchant land
// Enchanted land is snow.
// Whenever enchanted land is tapped for mana, its controller adds an additional one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GLITTERING_FROST,
        "Glittering Frost",
        "{2}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_supertype(Supertype::Snow)
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_supertypes: vec![Supertype::Snow],
            ..Default::default()
        },
    }))
    .with_ability(additional_mana_of_any_color())
}
