use crate::helpers::*;
use crate::ids::FOOD_CHAIN;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Food Chain: Exile a creature you control: Add X mana of any one color, where X is 1 plus the exiled creature's mana value. Spend this mana only to cast creature spells.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FOOD_CHAIN, "Food Chain", "{2}{G}").with_ability(mana_ability(
        vec![Cost::ExileMatching(creatures_you_control())],
        Effect::ProduceMana {
            mana: ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: Amount::Plus(
                    Box::new(Amount::Quantity {
                        of: Objects::PermanentsPaidForCost,
                        what: Quantity::ManaValue,
                    }),
                    1,
                ),
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        },
    ))
}
