use crate::helpers::*;
use crate::ids::CEMETERY_RECRUITMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cemetery Recruitment: Return target creature card from your graveyard to your hand. If it's a Zombie card, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CEMETERY_RECRUITMENT, "Cemetery Recruitment", "{1}{B}").spell(
        vec![TargetSpec::object(creature_card_in_your_graveyard())],
        Effect::if_else(
            Condition::Matches {
                what: Objects::Target(0),
                filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                    .subtype("Zombie"),
            },
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::draw(1),
            ]),
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
