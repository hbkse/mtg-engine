use crate::helpers::*;
use crate::ids::EARTHEN_ARMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Earthen Arms: Put two +1/+1 counters on target permanent.
// Awaken 4—{6}{G} (If you cast this spell for {6}{G}, also put four +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EARTHEN_ARMS, "Earthen Arms", "{1}{G}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent())],
            plus_one(Objects::Target(0), 2),
        )
        .awaken(4, "{6}{G}")
}
