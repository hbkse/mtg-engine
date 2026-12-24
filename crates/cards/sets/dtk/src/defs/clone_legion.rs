use crate::helpers::*;
use crate::ids::CLONE_LEGION;

use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Clone Legion: For each creature target player controls, create a token that's a copy of that creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLONE_LEGION, "Clone Legion", "{7}{U}{U}").spell(
        vec![TargetSpec::player()],
        token_copy(
            Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
            Default::default(),
        ),
    )
}
