use crate::helpers::*;
use crate::ids::SHRINE_OF_BOUNDLESS_GROWTH;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaType};

// Shrine of Boundless Growth: At the beginning of your upkeep and whenever you cast a green spell, put a charge counter on this artifact.
// {T}, Sacrifice this artifact: Add {C} for each charge counter on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        SHRINE_OF_BOUNDLESS_GROWTH,
        "Shrine of Boundless Growth",
        "{3}",
    )
    .with_ability(shrine_charge(Color::Green))
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::SacrificeThis],
        Effect::produce(ManaProduce::ChoiceCounted {
            options: vec![ManaType::Colorless],
            count: charge_counters(),
        }),
    ))
}
