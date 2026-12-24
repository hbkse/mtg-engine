use crate::helpers::*;
use crate::ids::EARTHBENDING_LESSON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Earthbending Lesson: Earthbend 4. (Target land you control becomes a 0/0 creature with haste that's still a land. Put four +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(EARTHBENDING_LESSON, "Earthbending Lesson", "{3}{G}")
        .with_subtypes(&["Lesson"])
        .spell(vec![land_you_control()], Effect::earthbend(0, 4))
}
