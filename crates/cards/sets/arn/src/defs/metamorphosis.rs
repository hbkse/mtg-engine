use crate::helpers::*;
use crate::ids::METAMORPHOSIS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;

// Metamorphosis: As an additional cost to cast this spell, sacrifice a creature.
// Add X mana of any one color, where X is 1 plus the sacrificed creature's mana value. Spend this mana only to cast creature spells.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(METAMORPHOSIS, "Metamorphosis", "{G}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![],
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
        )
}
