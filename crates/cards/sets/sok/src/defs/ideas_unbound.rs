use crate::helpers::*;
use crate::ids::IDEAS_UNBOUND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ideas Unbound: Draw three cards. Discard three cards at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IDEAS_UNBOUND, "Ideas Unbound", "{U}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![Effect::draw(3), at_next_end_step(discard(3))]),
        )
}
