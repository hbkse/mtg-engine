use crate::ids::FIELD_RESEARCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Field Research: Kicker {2}{U}
// Draw two cards. If this spell was kicked, draw three cards instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIELD_RESEARCH, "Field Research", "{2}{U}")
        .with_ability(Ability::kicker("{2}{U}"))
        .spell(
            vec![],
            Effect::if_else(Condition::Kicked, Effect::draw(3), Effect::draw(2)),
        )
}
