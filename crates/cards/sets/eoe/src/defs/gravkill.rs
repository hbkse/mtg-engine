use crate::ids::GRAVKILL;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gravkill: Exile target creature or Spacecraft.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GRAVKILL, "Gravkill", "{3}{B}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().any_of(vec![
            ObjectFilter::permanent().with_type(Creature),
            ObjectFilter::permanent().subtype("Spacecraft"),
        ]))],
        Effect::exile(Objects::Target(0)),
    )
}
