use crate::ids::BLOOD_SUN;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Blood Sun: When this enchantment enters, draw a card.
// All lands lose all abilities except mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLOOD_SUN, "Blood Sun", "{2}{R}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this enchantment enters, draw a card."),
        )
        // Rules 613.1f / 605.1a; 614.12: lands entering lose theirs too.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().with_type(CardType::Land),
            changes: CharacteristicChanges {
                lose_all_abilities: true,
                keep_mana_abilities: true,
                ..Default::default()
            },
        }))
}
