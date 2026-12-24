use crate::ids::GHOSTLY_VISIT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ghostly Visit: Destroy target nonblack creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GHOSTLY_VISIT, "Ghostly Visit", "{2}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().not_color(Color::Black),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
