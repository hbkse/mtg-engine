use crate::helpers::*;
use crate::ids::EARLY_FROST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Early Frost: Tap up to three target lands.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EARLY_FROST, "Early Frost", "{1}{U}").spell(
        vec![TargetSpec::object(land()).up_to(Amount::Fixed(3))],
        Effect::Tap(Objects::EachTarget),
    )
}
