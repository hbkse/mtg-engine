use crate::helpers::*;
use crate::ids::REPLICATION_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Replication Technique: Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also copy it. Players may choose new targets for their copies.)
// Create a token that's a copy of target permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REPLICATION_TECHNIQUE, "Replication Technique", "{4}{U}")
        .with_ability(Ability::demonstrate())
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
            token_copy(Objects::Target(0), Default::default()),
        )
}
