use crate::ids::GLARE_OF_HERESY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Glare of Heresy: Exile target white permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLARE_OF_HERESY, "Glare of Heresy", "{1}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().color(Color::White),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
