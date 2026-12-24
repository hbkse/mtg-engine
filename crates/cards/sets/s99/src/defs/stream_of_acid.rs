use crate::ids::STREAM_OF_ACID;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stream of Acid: Destroy target land or nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STREAM_OF_ACID, "Stream of Acid", "{2}{B}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with_type(CardType::Land),
            ObjectFilter::creature().not_color(Color::Black),
        ]))],
        Effect::Destroy(Objects::Target(0)),
    )
}
