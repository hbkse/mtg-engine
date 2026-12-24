use crate::ids::BENTHIC_EXPLORERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Benthic Explorers: {T}, Untap a tapped land an opponent controls: Add one mana of any type that land could produce.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BENTHIC_EXPLORERS,
        "Benthic Explorers",
        "{3}{U}",
        &["Merfolk", "Scout"],
        2,
        4,
    )
    .with_ability(Ability::mana_ability(
        vec![
            Cost::Tap,
            Cost::UntapMatching {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .opponent_controls(),
                count: 1,
            },
        ],
        Effect::produce(ManaProduce::could_produce_of(
            Objects::PermanentsPaidForCost,
            false,
        )),
    ))
}
