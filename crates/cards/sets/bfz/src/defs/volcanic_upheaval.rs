use crate::ids::VOLCANIC_UPHEAVAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Volcanic Upheaval: Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VOLCANIC_UPHEAVAL, "Volcanic Upheaval", "{3}{R}").spell(
        vec![mtg_engine_core::target::TargetSpec::object(
            mtg_engine_core::target::ObjectFilter::permanent()
                .with_type(mtg_engine_core::card::CardType::Land),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
