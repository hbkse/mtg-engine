use crate::ids::PLANAR_OUTBURST;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate};
use std::ops::Not;

// Planar Outburst: Destroy all nonland creatures.
// Awaken 4—{5}{W}{W}{W} (If you cast this spell for {5}{W}{W}{W}, also put four +1/+1 counters on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PLANAR_OUTBURST, "Planar Outburst", "{3}{W}{W}")
        .spell(
            vec![],
            Effect::Destroy(Objects::Matching(
                ObjectFilter::creature().with(Predicate::Type(vec![CardType::Land]).not()),
            )),
        )
        .awaken(4, "{5}{W}{W}{W}")
}
