use crate::helpers::*;
use crate::ids::FOLK_HERO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Folk Hero: Commander creatures you own have "Whenever you cast a spell that shares a creature type with this creature, draw a card. This ability triggers only once each turn."
pub fn card() -> CardDefinition {
    background(FOLK_HERO, "Folk Hero", "{1}{W}").with_ability(commander_creatures_have(
        Ability::triggered_once_per_turn(
            Trigger::you_cast(
                ObjectFilter::spell()
                    .shares(SharedQuality::CreatureType, ObjectFilter::attached_self()),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a spell that shares a creature type with this creature, draw a card. This ability triggers only once each turn."),
    ))
}
