use crate::ids::GLIMPSE_THE_SUN_GOD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Glimpse the Sun God: Tap X target creatures. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLIMPSE_THE_SUN_GOD, "Glimpse the Sun God", "{X}{W}").spell(
        vec![TargetSpec::creature().exactly(Amount::X)],
        Effect::seq(vec![Effect::Tap(Objects::EachTarget), Effect::scry(1)]),
    )
}
