use crate::helpers::*;
use crate::ids::TIMELINE_INQUIRY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Timeline Inquiry: Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 2 or more.)
// Draw three cards. Then discard a card unless this spell was cast using teamwork.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TIMELINE_INQUIRY, "Timeline Inquiry", "{3}{U}")
        .with_ability(Ability::teamwork(2))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::draw(3),
                Effect::when(
                    Condition::Not(Box::new(Condition::CastUsingTeamwork)),
                    discard(1),
                ),
            ]),
        )
}
