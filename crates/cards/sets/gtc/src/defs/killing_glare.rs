use crate::ids::KILLING_GLARE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Killing Glare: Destroy target creature with power X or less.
pub fn card() -> CardDefinition {
    CardDefinition::instant(KILLING_GLARE, "Killing Glare", "{X}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().max_power_amount(Amount::X),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
