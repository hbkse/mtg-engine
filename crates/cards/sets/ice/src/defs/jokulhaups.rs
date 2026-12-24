use crate::ids::JOKULHAUPS;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Jokulhaups: Destroy all artifacts, creatures, and lands. They can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(JOKULHAUPS, "Jokulhaups", "{4}{R}{R}").spell(
        vec![],
        Effect::destroy_no_regeneration(Objects::Matching(
            ObjectFilter::permanent().with(Predicate::Type(vec![Artifact, Creature, Land])),
        )),
    )
}
