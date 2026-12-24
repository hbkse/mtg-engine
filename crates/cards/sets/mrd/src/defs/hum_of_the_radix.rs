use crate::helpers::*;
use crate::ids::HUM_OF_THE_RADIX;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Hum of the Radix: Each artifact spell costs {1} more to cast for each artifact its controller controls.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HUM_OF_THE_RADIX, "Hum of the Radix", "{2}{G}{G}")
        // Two players: "its controller" is you for your spells, your opponent for
        // theirs.
        .with_ability(Ability::Static(StaticAbility::CostIncreaseBy {
            spells: ObjectFilter::spell()
                .with_type(CardType::Artifact)
                .you_control(),
            amount: artifacts_you_control(),
        }))
        .with_ability(Ability::Static(StaticAbility::CostIncreaseBy {
            spells: ObjectFilter::spell()
                .with_type(CardType::Artifact)
                .opponent_controls(),
            amount: count(artifact().opponent_controls()),
        }))
}
