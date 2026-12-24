use crate::ids::SALTBLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Saltblast: Destroy target nonwhite permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SALTBLAST, "Saltblast", "{3}{W}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_color(Color::White),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
