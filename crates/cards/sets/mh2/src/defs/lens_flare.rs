use crate::helpers::*;
use crate::ids::LENS_FLARE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lens Flare: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Lens Flare deals 5 damage to target attacking or blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LENS_FLARE, "Lens Flare", "{4}{W}")
        .with_ability(Ability::Affinity(artifact()))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::damage(5, 0),
        )
}
