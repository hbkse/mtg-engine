use crate::ids::GIGADROWSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gigadrowse: Replicate {U} (When you cast this spell, copy it for each time you paid its replicate cost. You may choose new targets for the copies.)
// Tap target permanent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GIGADROWSE, "Gigadrowse", "{U}")
        .with_ability(Ability::replicate("{U}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::Tap(Objects::Target(0)),
        )
}
