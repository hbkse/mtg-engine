use crate::helpers::*;
use crate::ids::WILD_ONSLAUGHT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Wild Onslaught: Kicker {4} (You may pay an additional {4} as you cast this spell.)
// Put a +1/+1 counter on each creature you control. If this spell was kicked, put two +1/+1 counters on each creature you control instead.
pub fn card() -> CardDefinition {
    let each = || Objects::Matching(creatures_you_control());
    CardDefinition::instant(WILD_ONSLAUGHT, "Wild Onslaught", "{3}{G}")
        .with_ability(Ability::kicker("{4}"))
        .spell(
            vec![],
            Effect::if_else(Condition::Kicked, plus_one(each(), 2), plus_one(each(), 1)),
        )
}
