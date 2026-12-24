use crate::helpers::*;
use crate::ids::GUIDELIGHT_MATRIX;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Guidelight Matrix: When this artifact enters, draw a card.
// {2}, {T}: Target Mount you control becomes saddled until end of turn. Activate only as a sorcery.
// {2}, {T}: Target Vehicle you control becomes an artifact creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GUIDELIGHT_MATRIX, "Guidelight Matrix", "{2}")
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Mount").you_control(),
                )],
                Effect::BecomeSaddled(Objects::Target(0)),
            )
            .with_text("{2}, {T}: Target Mount you control becomes saddled until end of turn. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Vehicle").you_control(),
                )],
                becomes_artifact_creature(Objects::Target(0), true),
            )
            .with_text("{2}, {T}: Target Vehicle you control becomes an artifact creature until end of turn."),
        )
}
