use crate::ids::BLAZING_HOPE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blazing Hope: Exile target creature with power greater than or equal to your life total.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BLAZING_HOPE, "Blazing Hope", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().min_power_amount(Amount::LifeOf(PlayerRef::Controller)),
        )],
        Effect::exile(Objects::Target(0)),
    )
}
