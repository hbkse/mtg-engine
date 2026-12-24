use crate::ids::SUNGOLD_BARRAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sungold Barrage: Destroy target creature with toughness 4 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUNGOLD_BARRAGE, "Sungold Barrage", "{2}{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().min_toughness(4),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
