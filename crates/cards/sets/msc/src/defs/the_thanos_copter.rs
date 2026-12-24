use crate::helpers::*;
use crate::ids::THE_THANOS_COPTER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Thanos-Copter: Flying, haste
// When The Thanos-Copter enters, Vehicles you control become artifact creatures until end of turn.
// Whenever a Vehicle you control deals combat damage to a player, draw a card.
// Crew 2
pub fn card() -> CardDefinition {
    let vehicles_you_control = || ObjectFilter::permanent().subtype("Vehicle").you_control();
    CardDefinition::artifact(THE_THANOS_COPTER, "The Thanos-Copter", "{6}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Flying, Haste])
        .with_ability(
            // Rule 611.2c: the Vehicles as the ability resolves.
            Ability::when_enters(becomes_artifact_creature(
                Objects::Matching(vehicles_you_control()),
                true,
            ))
            .with_text("When The Thanos-Copter enters, Vehicles you control become artifact creatures until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    vehicles_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever a Vehicle you control deals combat damage to a player, draw a card."),
        )
        .with_ability(Ability::crew(2))
}
