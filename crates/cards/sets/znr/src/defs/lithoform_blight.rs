use crate::helpers::*;
use crate::ids::LITHOFORM_BLIGHT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Lithoform Blight: Enchant land
// When this Aura enters, draw a card.
// Enchanted land loses all land types and abilities and has "{T}: Add {C}" and "{T}, Pay 1 life: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LITHOFORM_BLIGHT,
        "Lithoform Blight",
        "{1}{B}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            lose_all_land_types: true,
            lose_all_abilities: true,
            add_abilities: vec![
                Ability::tap_for_mana(ManaType::Colorless),
                Ability::mana_ability(
                    vec![Cost::Tap, Cost::PayLife(1)],
                    Effect::produce(ManaProduce::Choice {
                        options: all_colors(),
                        count: 1,
                    }),
                ),
            ],
            ..Default::default()
        },
    }))
}
