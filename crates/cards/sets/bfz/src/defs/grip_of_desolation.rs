use crate::ids::GRIP_OF_DESOLATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grip of Desolation: Devoid (This card has no color.)
// Exile target creature and target land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRIP_OF_DESOLATION, "Grip of Desolation", "{4}{B}{B}")
        .devoid()
        .spell(
            vec![
                TargetSpec::creature(),
                // A second "target" (rule 115.3): a land creature can be both.
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .separate_word(),
            ],
            Effect::exile(Objects::EachTarget),
        )
}
