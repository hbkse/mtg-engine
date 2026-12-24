use crate::ids::IMPLODE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Implode: Destroy target land.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMPLODE, "Implode", "{4}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::draw(1)]),
    )
}
