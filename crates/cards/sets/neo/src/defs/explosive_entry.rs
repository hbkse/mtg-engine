use crate::helpers::*;
use crate::ids::EXPLOSIVE_ENTRY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Explosive Entry: Destroy up to one target artifact. Put a +1/+1 counter on up to one target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EXPLOSIVE_ENTRY, "Explosive Entry", "{1}{R}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Artifact)).optional(),
            // Rule 115.3: a second "target", so an artifact creature may be both.
            TargetSpec::creature().optional().separate_word(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            plus_one_counter(Objects::Target(1)),
        ]),
    )
}
